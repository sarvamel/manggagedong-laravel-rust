# Usage

All methods are on `Kitchen`, a zero-sized service: `Kitchen::new()` returns a value that can
be copied and reused. The multi-step writes run inside one transaction; `plan` is a single
insert. Errors are `ManggaError`; see [Errors](errors.md).

## Plan a batch

```rust
use manggagedong_laravel::{Kitchen, ManggaResult, NewBatch, PrepBatch};

async fn plan(kitchen: &Kitchen, recipe_id: i64) -> ManggaResult<PrepBatch> {
    kitchen
        .plan(
            NewBatch::new("batch-1", recipe_id, 2_000, "kemang")
                .reference("production:morning"),
        )
        .await
}
```

`NewBatch::new(key, recipe_id, output_quantity, outlet_key)` stores the quantity in the recipe
output unit. `reference` is optional; it is trimmed, an empty string becomes `None`, and a value
over 255 bytes returns `InvalidKey`
([`src/support/normalize_reference.rs:3-22`](../src/support/normalize_reference.rs#L3-L22)).

Validation runs in this order
([`src/services/kitchen/plan.rs:15-54`](../src/services/kitchen/plan.rs#L15-L54)):

1. Key: trimmed, 1–150 bytes, no whitespace.
2. Outlet: trimmed, 1–191 bytes, no whitespace.
3. Reference: length only.
4. Output quantity: positive.
5. Recipe: must exist by ID. It does not have to be active.
6. Output item: must exist, must have a `ledger_key`.
7. Unit check: `recipe.output_unit` must equal `output.base_unit`.
8. Duplicate key: returns `DuplicateKey` before insert.

The batch starts as `planned`, with `started_at` and `completed_at` null. The insert is a single
statement, not a transaction; the unique index on `key` is the final duplicate guard, so a
concurrent race surfaces as `Database`.

## Start a batch

```rust
use manggagedong_laravel::{Kitchen, ManggaResult, PrepBatch};

async fn start(kitchen: &Kitchen, batch_id: i64) -> ManggaResult<PrepBatch> {
    kitchen.start(batch_id).await
}
```

| Current status | Result |
| --- | --- |
| `planned` | Sets `in_progress` and `started_at` |
| `in_progress` | Returns the row unchanged |
| `completed` | `InvalidBatchStatus` with action `start` |
| `cancelled` | `InvalidBatchStatus` with action `start` |
| missing | `BatchNotFound` |

The read uses `lock_for_update` inside a transaction
([`src/services/kitchen/start.rs:15-44`](../src/services/kitchen/start.rs#L15-L44)).

## Complete a batch

```rust
use manggagedong_laravel::{BatchResult, Kitchen, ManggaResult};

async fn complete(kitchen: &Kitchen, batch_id: i64) -> ManggaResult<BatchResult> {
    kitchen
        .complete(batch_id, "manggagedong:batch:batch-1:complete")
        .await
}
```

`complete` requires `in_progress`. It explodes the batch recipe with
`expand_subrecipes = true` and no modifiers, then writes:

- one `prep_out` movement of `-line.quantity` for every explosion line at
  `outlet:{outlet_key}`, reference `batch:{batch_key}`;
- one `prep_in` movement of `+output_quantity` for the batch output, same location and
  reference;
- one `BatchMovement` row per movement, with the Jambubiji `movement_id`;
- the batch status `completed` and `completed_at`.

The whole completion is one outer transaction
([`src/services/kitchen/complete.rs:24-121`](../src/services/kitchen/complete.rs#L24-L121)).
If any movement fails, no document row and no ledger change survive.

The idempotency key is normalized as a key (1–150 bytes, no whitespace). It is used in the
ledger keys:

```text
{prefix}:out:{item_id}
{prefix}:in
```

A replay of a completed batch returns the stored batch and its movements in ID order without
calling the ledger or dispatching the event
([`src/services/kitchen/complete.rs:27-36`](../src/services/kitchen/complete.rs#L27-L36)).

A zero or negative explosion line aborts the completion with `InvalidQuantity`
([`src/services/kitchen/complete.rs:59-61`](../src/services/kitchen/complete.rs#L59-L61)).
This can happen when a very small line rounds to zero during unit conversion.

`BatchCompleted` is dispatched after the transaction commits
([`src/services/kitchen/complete.rs:123-130`](../src/services/kitchen/complete.rs#L123-L130)).
A listener failure is returned to the caller, but the batch stays completed.

## Cancel a batch

```rust
use manggagedong_laravel::{Kitchen, ManggaResult, PrepBatch};

async fn cancel(kitchen: &Kitchen, batch_id: i64) -> ManggaResult<PrepBatch> {
    kitchen.cancel(batch_id).await
}
```

Only a `planned` batch can be cancelled. Cancelling an already cancelled batch returns it
unchanged. A started or completed batch returns `InvalidBatchStatus`
([`src/services/kitchen/cancel.rs:14-41`](../src/services/kitchen/cancel.rs#L14-L41)). Cancel
writes no ledger movement.

## Fulfill an order line

```rust
use manggagedong_laravel::{FulfillOrderLine, Fulfillment, Kitchen, ManggaResult};

async fn fulfill(kitchen: &Kitchen, recipe_id: i64) -> ManggaResult<Fulfillment> {
    kitchen
        .fulfill(FulfillOrderLine::new(
            "order-1:1",
            recipe_id,
            "order-1",
            1,
            "kemang",
            2,
        ))
        .await
}
```

`FulfillOrderLine::new(key, recipe_id, order_key, order_line_id, outlet_key, quantity)`.
`quantity` is the number of recipe outputs. The method:

1. Normalizes the fulfillment key, order key, and outlet. The order key uses the same rules as a
   key: 1–150 bytes, no whitespace.
2. Requires `quantity > 0` and `order_line_id > 0`.
3. Returns the existing fulfillment when the key matches, before resolving the recipe
   ([`src/services/kitchen/fulfill.rs:27-33`](../src/services/kitchen/fulfill.rs#L27-L33)).
4. Resolves the recipe by ID, then re-checks the key inside the transaction.
5. Explodes the recipe with sub-recipes and no modifiers.
6. Creates the fulfillment as `done`, then one `FulfillmentLine` and one `sale` movement of
   `-line.quantity` per explosion line, reference `order:{order_key}`.

The fulfillment does not deduct the sold product's stock. It deducts ingredients only. If an
ingredient lacks stock, Jambubiji returns `InsufficientBalance` and the transaction rolls back;
the test at [`tests/kitchen.rs:197-219`](../tests/kitchen.rs#L197-L219) covers this.

A replay returns the stored row even when the recipe, order, outlet, or quantity differ. The key
is the identity.

## Reverse a fulfillment

```rust
use manggagedong_laravel::{Kitchen, ManggaError, ManggaResult};

async fn reverse(kitchen: &Kitchen, fulfillment_id: i64) -> ManggaResult<()> {
    kitchen.reverse_fulfillment(fulfillment_id).await
}
```

The method locks the fulfillment, returns `Ok(())` when it is already `reversed`, and otherwise
credits every stored line with `+line.quantity` as `refund` at
`outlet:{fulfillment.outlet_key}`, reference `fulfillment:{fulfillment.key}`. It then marks the
row `reversed` ([`src/services/kitchen/reverse_fulfillment.rs:14-59`](../src/services/kitchen/reverse_fulfillment.rs#L14-L59)).

Reversal uses the stored line quantities, not a fresh explosion. A recipe change after the sale
does not change the refund.

An unknown ID returns `FulfillmentNotFound`.

## Record waste

```rust
use manggagedong_laravel::{Kitchen, ManggaResult, NewWaste, Waste, WasteReason};

async fn waste(kitchen: &Kitchen, item_id: i64) -> ManggaResult<Waste> {
    kitchen
        .record_waste(
            NewWaste::new("waste-1", item_id, 10, "kemang", WasteReason::Spillage)
                .reference("shift:closing"),
        )
        .await
}
```

`NewWaste::new(key, item_id, quantity, outlet_key, reason)`. The quantity is in the item's base
unit. `WasteReason` is `Expired`, `Damaged`, `Spillage`, or `Test`.

The method normalizes the key, outlet, quantity, and reference, returns the stored waste when
the key matches, then applies one `waste` movement of `-quantity`. The ledger reference is the
supplied reference, or `waste:{key}` when none is given
([`src/services/kitchen/record_waste.rs:16-61`](../src/services/kitchen/record_waste.rs#L16-L61)).

A replay ignores a different item, quantity, or reason. The key is the identity.

## Read methods

All reads return `Ok(None)` for a missing document; they do not return `BatchNotFound` or
`FulfillmentNotFound`.

| Method | Result | Order |
| --- | --- | --- |
| `find_batch(id)` | `Option<PrepBatch>` | n/a |
| `batch_movements(batch_id)` | `Vec<BatchMovement>` | `id` ascending |
| `find_fulfillment(id)` | `Option<Fulfillment>` | n/a |
| `fulfillment_lines(fulfillment_id)` | `Vec<FulfillmentLine>` | `id` ascending |
| `find_waste(id)` | `Option<Waste>` | n/a |

`batch_movements` and `fulfillment_lines` return an empty vector for an unknown parent; they do
not verify that the parent exists
([`src/services/kitchen/find.rs:6-41`](../src/services/kitchen/find.rs#L6-L41)).

## Typed IDs and consumer helpers

`BatchId` and `FulfillmentId` are `i64` newtypes with `new`, `get`, `From<i64>`, and
`From<Id> for i64`. `HasBatch` and `HasFulfillment` let a consumer model expose the optional
reference.

```rust
use manggagedong_laravel::{BatchId, HasBatch, Kitchen, ManggaResult, PrepBatch};

struct OrderLine {
    batch_id: Option<i64>,
}

impl HasBatch for OrderLine {
    fn batch_id(&self) -> Option<BatchId> {
        self.batch_id.map(BatchId::new)
    }
}

async fn load(kitchen: &Kitchen, line: &OrderLine) -> ManggaResult<Option<PrepBatch>> {
    kitchen.batch_for(line).await
}
```

| Method | Behavior |
| --- | --- |
| `find_batch_by_id(BatchId)` | Delegates to `find_batch` |
| `batch_for(&impl HasBatch)` | `None` when the owner has no batch |
| `batches_by_ids(&[BatchId])` | Empty vector for an empty slice; ordered by ID; duplicates collapse |
| `find_fulfillment_by_id(FulfillmentId)` | Delegates to `find_fulfillment` |
| `fulfillment_for(&impl HasFulfillment)` | `None` when the owner has no fulfillment |
| `find_fulfillment_by_key(&str)` | Trims the key, exact match, no normalization |
| `fulfillments_for_order(&str)` | Trims the order key, exact match, ordered by ID |
| `fulfillments_by_ids(&[FulfillmentId])` | Empty vector for an empty slice; ordered by ID |

`find_fulfillment_by_key` and `fulfillments_for_order` do not validate the key length or
whitespace; they only trim
([`src/services/kitchen/integration.rs:50-64`](../src/services/kitchen/integration.rs#L50-L64)).

## Adding a consumer column

`batch_column` and `fulfillment_column` add a nullable `big_integer` column plus an index. They
add no foreign key, because the package does not know the consumer table.

```rust
use laravel::db::schema::Blueprint;
use manggagedong_laravel::{batch_column, fulfillment_column};

fn order_lines(table: &mut Blueprint) {
    table.id();
    batch_column(table);
    table.timestamps();
}

fn receipts(table: &mut Blueprint) {
    table.id();
    fulfillment_column(table);
    table.timestamps();
}
```

The column names are `batch_id` and `fulfillment_id`, exported as `BATCH_COLUMN` and
`FULFILLMENT_COLUMN` ([`src/integration.rs:5-12`](../src/integration.rs#L5-L12),
[`src/integration.rs:82-92`](../src/integration.rs#L82-L92)).

## A complete day

```text
1. plan(Batch A)                  status planned
2. start(Batch A)                 status in_progress
3. complete(Batch A, key)         prep_out ingredients, prep_in output
4. fulfill(order line 1)          sale ingredients
5. reverse_fulfillment(id)        refund ingredients, status reversed
6. record_waste(spoiled milk)     waste movement
7. cancel(Batch B)                planned -> cancelled, no movement
```

Every step is safe to retry with the same key. The ledger rejects a key reused for a different
movement with `Ledger(KeyConflict)`; this package derives its keys from the caller's key and the
document, so a retry of the same document is consistent.
