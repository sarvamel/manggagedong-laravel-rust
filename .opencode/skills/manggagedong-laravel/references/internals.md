# Internals

Scope: the model a caller needs to predict public results. Version: `0.1.2` (`53e46c5`).
Mirrors: `docs/architecture.md`.

## Representation

The five models are `#[model(...)]` structs with public fields and framework timestamps
(`src/models/prep_batch.rs:32-60`, `src/models/batch_movement.rs:26-43`,
`src/models/fulfillment.rs:26-50`, `src/models/fulfillment_line.rs:4-19`,
`src/models/waste.rs:32-53`). Column enums implement `as_str` and derive `Enum`
(`src/models/prep_batch.rs:6-30`, `src/models/batch_movement.rs:6-24`,
`src/models/fulfillment.rs:6-24`, `src/models/waste.rs:6-30`).

`NewBatch`, `FulfillOrderLine`, `NewWaste`, and `BatchResult` are plain structs with public
fields (`src/support/types/new_batch.rs:1-32`,
`src/support/types/fulfill_order_line.rs:1-36`, `src/support/types/new_waste.rs:1-43`,
`src/support/types/batch_result.rs:1-10`).

`Kitchen` is zero-sized; every method builds queries and ledger calls from the models
(`src/services/kitchen/mod.rs:19-28`).

## Schema

The migration creates five tables in one function
(`database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs:4-91`).

| Table | Columns | Indexes |
| --- | --- | --- |
| `manggagedong_batches` | `id`, `key` (191, unique), `recipe_id`, `output_item_id`, `output_quantity`, `outlet_key` (191), `status`, `started_at`, `completed_at`, `reference`, timestamps | unique `key`; `(status, outlet_key)`; `recipe_id` |
| `manggagedong_batch_movements` | `id`, `batch_id` (cascade), `item_id`, `quantity`, `kind`, `movement_id` (nullable), `created_at` | `batch_id`; `item_id` |
| `manggagedong_fulfillments` | `id`, `key` (191, unique), `recipe_id`, `order_key` (191), `order_line_id`, `outlet_key` (191), `quantity`, `status`, timestamps | unique `key`; `order_key`; `(status, outlet_key)` |
| `manggagedong_fulfillment_lines` | `id`, `fulfillment_id` (cascade), `item_id`, `quantity`, `movement_id` (nullable), `created_at` | `fulfillment_id`; `item_id` |
| `manggagedong_waste` | `id`, `key` (191, unique), `item_id`, `quantity`, `outlet_key` (191), `reason`, `reference`, `movement_id` (nullable), `created_at` | unique `key`; `(outlet_key, reason)`; `item_id` |

`quantity` is signed on batch movements and positive on fulfillment lines and waste. The
`movement_id` columns are nullable because the document is written around the ledger call, but
every current write path fills them.

The only cross-table references are package-internal: `batch_id` and `fulfillment_id`, both
cascading. `recipe_id`, `item_id`, and `movement_id` have no foreign key
(`database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs:27-30`,
`:62-65`).

## Shared helpers

| Helper | Behavior | Source |
| --- | --- | --- |
| `item(id)` | `Catalog::find_item_by_id`, `ItemNotFound` when `None` | `src/services/kitchen/mod.rs:30-36` |
| `recipe(id)` | `Recipes::find`, `RecipeNotFound` when `None` | `src/services/kitchen/mod.rs:38-43` |
| `ledger_key(item)` | Clones `item.ledger_key`, `MissingLedgerKey` when `None` | `src/services/kitchen/mod.rs:45-47` |
| `location(outlet)` | `format!("outlet:{outlet_key}")` | `src/services/kitchen/mod.rs:49-51` |
| `lock_batch(id)` | `SELECT ... FOR UPDATE` by ID, `BatchNotFound` when missing | `src/services/kitchen/mod.rs:53-59` |

`item` maps a Nanasmadu error to `ManggaError::Database(error.into())`. `recipe` propagates a
`PisangError` through `?`, so it becomes `ManggaError::Recipe`.

## Plan

`plan` validates then inserts, without a transaction:

```text
key       normalize_key
outlet    normalize_outlet
reference normalize_reference
quantity  positive
recipe    recipe(recipe_id)
output    item(recipe.output_item_id)
          ledger_key(output)
          recipe.output_unit == output.base_unit
          duplicate key query
          create PrepBatch { status: Planned, started_at: None, completed_at: None }
```

Source: `src/services/kitchen/plan.rs:15-54`. The stored `output_item_id` is the recipe's
output item, not the recipe's `product_item_id`; a variant recipe and a product recipe can
produce the same item.

The duplicate check and insert are separate statements. The unique index on `key` is the final
guard; a race becomes `Database`.

## Start and cancel

Both lock, match the status, and use `update!`. `start` sets `status` and `started_at`;
`cancel` sets only `status`. Neither touches the ledger. The transaction result goes through
`unpack`, so `BatchNotFound` and `InvalidBatchStatus` keep their variants
(`src/services/kitchen/start.rs:15-44`, `src/services/kitchen/cancel.rs:14-41`).

## Complete

`complete` normalizes the idempotency key before the transaction. Inside, it locks the batch and
branches:

- `Completed`: reads movements ordered by ID and returns `BatchResult`.
- `Planned` or `Cancelled`: `InvalidBatchStatus { action: "complete" }`.
- `InProgress`: continues.

It then calls:

```text
Recipes::new().explode(batch.recipe_id, batch.output_quantity, &[], true)
```

For every line, it resolves the item, requires a ledger key, rejects a non-positive quantity,
applies `-line.quantity` as `prep_out` with reference `batch:{batch.key}`, and inserts a
`BatchMovement` with the movement ID. It then applies `+batch.output_quantity` as `prep_in` for
the output item, inserts the last movement, and updates the batch with `completed` and
`completed_at` (`src/services/kitchen/complete.rs:48-117`).

The ledger idempotency keys are:

```text
{prefix}:out:{item_id}
{prefix}:in
```

where `prefix` is the normalized caller key. The explosion aggregates lines by `(item_id, unit)`,
so each item appears once as an ingredient.

After the transaction, `unpack` recovers the result, and `BatchCompleted` is dispatched with
`?`. A dispatch failure returns an error after the commit
(`src/services/kitchen/complete.rs:123-132`).

## Fulfill

`fulfill` normalizes four inputs, checks `order_line_id`, and returns the existing row when the
key matches. It resolves the recipe, then inside a transaction re-checks the key, explodes with
`&[]` modifiers and sub-recipes enabled, creates the `Done` fulfillment, and writes one
`FulfillmentLine` plus one `sale` movement per line. The reference is `order:{order_key}` and
the idempotency key is `manggagedong:fulfill:{key}:line:{item_id}`
(`src/services/kitchen/fulfill.rs:17-91`).

The pre-check is outside the transaction and without a lock. A duplicate race is settled by the
unique index on `key`; the loser's transaction, including its ledger calls, rolls back.

## Reverse

`reverse_fulfillment` locks the fulfillment, returns `Ok(())` when `Reversed`, reads lines by
ID, applies `+line.quantity` as `refund` with reference `fulfillment:{key}`, and updates the
status. The idempotency key is `manggagedong:fulfill:{key}:reverse:{item_id}`
(`src/services/kitchen/reverse_fulfillment.rs:14-59`).

## Waste

`record_waste` normalizes key, outlet, quantity, and reference, returns the existing row when
the key matches, then inside a transaction re-checks the key, resolves the item and ledger key,
applies `-quantity` as `waste`, and inserts the row. The reference is the supplied value or
`waste:{key}`; the idempotency key is `manggagedong:waste:{key}`
(`src/services/kitchen/record_waste.rs:16-61`).

## Explosion behavior inherited from Pisangambon

The root recipe is loaded by ID, so `active` does not matter for the root. Sub-recipes are
resolved with `resolve(item.id, None, now)`, so a sub-recipe must be active and effective at the
call time. Modifiers are never passed. A cycle returns `RecipeCycle`; nesting past eight levels
returns `TooDeep`; a zero sub-quantity drops the line; a sub-recipe unit mismatch keeps the item
as a raw ingredient and adds a warning
(`pisangambon-laravel` `0.1.0`). The warnings are discarded by this package; only the lines are
used.

## Concurrency

`lock_batch` is a `lock_for_update` on the batch row inside the caller's transaction.
`reverse_fulfillment` locks the fulfillment directly. `plan`, `fulfill`, and `record_waste`
insert without a preceding lock; their unique `key` indexes are the race guard.

| Operation | Lock | Duplicate race |
| --- | --- | --- |
| `plan` | none | `Database` |
| `start` | batch | serialized |
| `complete` | batch | serialized |
| `cancel` | batch | serialized |
| `fulfill` | none | `Database`; transaction rolls back |
| `reverse_fulfillment` | fulfillment | serialized |
| `record_waste` | none | `Database`; transaction rolls back |

SQLite ignores row locks; PostgreSQL and MySQL enforce them.

## Event

`BatchCompleted` derives `Event` and carries `batch_id` and `outlet_key`
(`src/events.rs:5-12`). It is the only event. It is dispatched after commit; a listener failure
propagates through `?` and does not change the committed batch.

## Dependency boundary

`src` imports `nanasmadu_laravel`, `pisangambon_laravel`, and `jambubiji_laravel`
(`src/services/kitchen/mod.rs:13-14`, `src/services/kitchen/*.rs`). It does not import
`sawomatang_laravel`; unit conversion is inside Pisangambon. It does not import a consumer
crate. Consumers use `BatchId`, `HasBatch`, `batch_column`, `FulfillmentId`,
`HasFulfillment`, and `fulfillment_column` (`src/integration.rs:5-92`).

## Build

`build.rs` reruns the build when `database/migrations` or `tests/database/migrations` changes
(`build.rs:1-7`). The provider embeds the migration directory and calls `discover`
(`src/provider.rs:4-14`).

## Sources

- `src/models/*.rs`: five models and four enums.
- `src/services/kitchen/*.rs`: every path.
- `src/support/*.rs`: normalization, positivity, input types.
- `src/integration.rs:1-92`: consumer surface.
- `src/events.rs:1-12`: event.
- `src/error.rs:1-101`: errors and `unpack`.
- `database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs:1-91`: schema.
- `build.rs:1-7`: rebuild paths.
