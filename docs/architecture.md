# Architecture

This document describes the model a caller needs to predict results: where state lives, which
operations share a transaction, how retries stay idempotent, and where the package boundary is.

## Crate map

| Path | Responsibility |
| --- | --- |
| `src/lib.rs` | Public re-exports |
| `src/models/` | Five models and four column enums |
| `src/services/kitchen/` | `Kitchen`, one file per operation plus reads and typed-ID helpers |
| `src/support/` | Normalization, positivity, input and value types |
| `src/integration.rs` | Consumer column, typed IDs, and traits |
| `src/error.rs` | `ManggaError`, `ManggaResult`, and `unpack` |
| `src/events.rs` | `BatchCompleted` |
| `src/provider.rs` | Migration registration and `discover` |
| `database/migrations/` | Five tables in one migration |
| `playground/` | Minimal application with a smoke test |

`src/lib.rs` exports `Kitchen`, the models, the input builders, `BatchResult`, `BatchCompleted`,
`ManggaError`, and the integration surface
([`src/lib.rs:28-40`](../src/lib.rs#L28-L40)).

## Schema

The migration creates all five tables inside one function. Each `create` is its own statement
([`database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs:4-91`](../database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs#L4-L91)).

| Table | Columns | Indexes |
| --- | --- | --- |
| `manggagedong_batches` | `id`, `key` (191, unique), `recipe_id`, `output_item_id`, `output_quantity`, `outlet_key` (191), `status`, `started_at`, `completed_at`, `reference`, timestamps | unique `key`; `(status, outlet_key)`; `recipe_id` |
| `manggagedong_batch_movements` | `id`, `batch_id` (cascade), `item_id`, `quantity` signed, `kind`, `movement_id` (nullable), `created_at` | `batch_id`; `item_id` |
| `manggagedong_fulfillments` | `id`, `key` (191, unique), `recipe_id`, `order_key` (191), `order_line_id`, `outlet_key` (191), `quantity`, `status`, timestamps | unique `key`; `order_key`; `(status, outlet_key)` |
| `manggagedong_fulfillment_lines` | `id`, `fulfillment_id` (cascade), `item_id`, `quantity` positive, `movement_id` (nullable), `created_at` | `fulfillment_id`; `item_id` |
| `manggagedong_waste` | `id`, `key` (191, unique), `item_id`, `quantity`, `outlet_key` (191), `reason`, `reference`, `movement_id` (nullable), `created_at` | unique `key`; `(outlet_key, reason)`; `item_id` |

The only foreign keys are `batch_id` to `manggagedong_batches` and `fulfillment_id` to
`manggagedong_fulfillments`, both cascading
([`database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs:27-30`](../database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs#L27-L30),
[`database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs:62-65`](../database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs#L62-L65)).
`recipe_id`, `item_id`, and `movement_id` are plain big integers; the package never reads a
sibling table directly.

`status`, `kind`, and `reason` are strings. The enums implement `as_str` for the stored label
and derive `Enum` for the round trip
([`src/models/prep_batch.rs:6-30`](../src/models/prep_batch.rs#L6-L30),
[`src/models/batch_movement.rs:6-24`](../src/models/batch_movement.rs#L6-L24),
[`src/models/fulfillment.rs:6-24`](../src/models/fulfillment.rs#L6-L24),
[`src/models/waste.rs:6-30`](../src/models/waste.rs#L6-L30)).

## Write paths

### Plan

`plan` validates and inserts; there is no outer transaction. `Recipes::find` and
`Catalog::find_item_by_id` are reads. The duplicate check and the insert are separate
statements, so the unique index is the final guard
([`src/services/kitchen/plan.rs:15-54`](../src/services/kitchen/plan.rs#L15-L54)).

The unit check compares `recipe.output_unit` with `output.base_unit`. It exists because
completion credits `batch.output_quantity` to the output item without another conversion.
A batch planned against a mismatched recipe would add the wrong number of base units.

### Start and cancel

Both open a transaction, lock the batch with `lock_for_update`, check the status, and update.
No ledger call happens ([`src/services/kitchen/start.rs:15-44`](../src/services/kitchen/start.rs#L15-L44),
[`src/services/kitchen/cancel.rs:14-41`](../src/services/kitchen/cancel.rs#L14-L41)).

### Complete

`complete` is the largest path
([`src/services/kitchen/complete.rs:21-133`](../src/services/kitchen/complete.rs#L21-L133)):

1. Normalize the idempotency key.
2. Open a transaction and lock the batch.
3. If `completed`, read the stored movements and return.
4. Reject `planned` and `cancelled`.
5. Explode the recipe with `expand_subrecipes = true`, no modifiers.
6. For each line: resolve the item, require a ledger key, require a positive quantity, apply
   `-quantity` as `prep_out`, insert a `BatchMovement`.
7. Resolve the output item, apply `+output_quantity` as `prep_in`, insert a `BatchMovement`.
8. Set `completed` and `completed_at`.
9. Commit, then dispatch `BatchCompleted`.

Because steps 5 to 8 share one transaction, a failure in any ledger call rolls back the status
and every movement. Jambubiji's `ApplyStock` opens its own nested transaction, but the framework
propagates the outer one.

### Fulfill

`fulfill` does a cheap pre-check outside the transaction so a replay returns quickly, then
repeats the check inside the transaction
([`src/services/kitchen/fulfill.rs:17-91`](../src/services/kitchen/fulfill.rs#L17-L91)):

1. Normalize key, order key, outlet; require positive quantity and `order_line_id`.
2. Return the existing fulfillment when the key matches.
3. Resolve the recipe by ID.
4. Open a transaction, re-check the key, explode the recipe.
5. Create the fulfillment as `done`.
6. For each line: resolve the item, require a ledger key and a positive quantity, apply
   `-quantity` as `sale`, insert a `FulfillmentLine`.

The pre-check is not locked. Two concurrent requests with the same key can both pass it; the
unique index on `fulfillments.key` makes the loser fail with `Database`, and its transaction
rolls back. A replay after the winner commits returns the stored row.

### Reverse

`reverse_fulfillment` locks the fulfillment, returns early when it is already reversed, reads
the stored lines, credits each as `refund`, and updates the status
([`src/services/kitchen/reverse_fulfillment.rs:14-59`](../src/services/kitchen/reverse_fulfillment.rs#L14-L59)).

### Waste

`record_waste` uses the same pre-check and transactional re-check pattern as `fulfill`, then
applies one `waste` movement and inserts the row
([`src/services/kitchen/record_waste.rs:16-61`](../src/services/kitchen/record_waste.rs#L16-L61)).

## Idempotency

There are two layers.

**Document keys.** `fulfill` and `record_waste` use the row key. `complete` uses the batch
status. A replay never reaches the ledger.

**Ledger keys.** Every `ApplyStock` carries a key derived from the caller's input:

| Operation | Ledger key |
| --- | --- |
| Complete, ingredient | `{prefix}:out:{item_id}` |
| Complete, output | `{prefix}:in` |
| Fulfill, line | `manggagedong:fulfill:{key}:line:{item_id}` |
| Reverse, line | `manggagedong:fulfill:{key}:reverse:{item_id}` |
| Waste | `manggagedong:waste:{key}` |

Jambubiji returns the existing movement when the key matches item, location, delta, kind, and
reference; otherwise it returns `KeyConflict` (see `Ledger::apply` in the Jambubiji source). The
document-key layer means a replay of this package rarely reaches that check.

The `complete` prefix is the normalized caller key. Its maximum useful length is 150 bytes.
The derived fulfillment and reversal keys add a suffix to a key that can also be 150 bytes,
so a near-maximum key plus a long item ID can exceed Jambubiji's 191-byte idempotency limit and
return `Ledger(InvalidKey)`.

## Concurrency

| Operation | Lock | Race outcome |
| --- | --- | --- |
| `plan` | none | Duplicate key fails with `Database` from the unique index |
| `start` | `lock_for_update` on the batch | Serialized; second caller sees `in_progress` |
| `complete` | `lock_for_update` on the batch | Serialized; second caller sees `completed` |
| `cancel` | `lock_for_update` on the batch | Serialized; second caller sees `cancelled` |
| `fulfill` | none before insert; row key unique | Loser fails with `Database`, transaction rolls back |
| `reverse_fulfillment` | `lock_for_update` on the fulfillment | Serialized; second caller returns `Ok(())` |
| `record_waste` | none before insert; row key unique | Loser fails with `Database`, transaction rolls back |

`lock_batch` is the shared helper
([`src/services/kitchen/mod.rs:53-59`](../src/services/kitchen/mod.rs#L53-L59)). SQLite ignores
row locks, so the serialization above is the PostgreSQL and MySQL behavior; SQLite relies on
its database-level write lock.

## Event

`BatchCompleted { batch_id, outlet_key }` is dispatched after the completion transaction
commits ([`src/events.rs:5-12`](../src/events.rs#L5-L12)). A listener that fails turns the call
into a framework error through `?`, after the batch is already committed. A retry returns the
stored result and does not dispatch again.

No other operation dispatches an event.

## Error boundary

Domain errors travel through `laravel::Error` inside transactions and are recovered by
`unpack`, which downcasts in this order: `ManggaError`, `PisangError` to `Recipe`,
`LedgerError` to `Ledger`, otherwise `Database`
([`src/error.rs:88-101`](../src/error.rs#L88-L101)).

A database failure inside `Recipes::find` therefore surfaces as `Recipe(PisangError::Database)`,
not `Database`. A failure inside `Catalog::find_item_by_id` is mapped to
`Database(error.into())` at the call site
([`src/services/kitchen/mod.rs:30-36`](../src/services/kitchen/mod.rs#L30-L36)).

## Dependency direction

The package depends on Nanasmadu, Pisangambon, and Jambubiji. It does not know about any
consumer package. Consumers add `batch_id` or `fulfillment_id` to their own tables with the
exported helpers and implement `HasBatch` or `HasFulfillment`. There is no foreign key from a
consumer table to a package table, and no package table refers to a consumer table.

## Build

`build.rs` reruns the build when `database/migrations` or `tests/database/migrations` changes
([`build.rs:1-7`](../build.rs#L1-L7)).

The package has no configuration file, no cached state, and no background task. Every call is
one service invocation.
