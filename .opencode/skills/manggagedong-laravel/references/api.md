# API

Scope: the public surface of `manggagedong-laravel`. Version: `0.1.2` (`53e46c5`). Mirrors:
`README.md#api` and `docs/usage.md`.

## Models

### `PrepBatch`

| Item | Value |
| --- | --- |
| Shape | `#[model(table = "manggagedong_batches")] pub struct PrepBatch` |
| Fields | `id: i64`, `key: String`, `recipe_id: i64`, `output_item_id: i64`, `output_quantity: i64`, `outlet_key: String`, `status: BatchStatus`, `started_at: Option<Timestamp>`, `completed_at: Option<Timestamp>`, `reference: Option<String>`, `created_at`, `updated_at` |
| Default | `status` is `Planned` |
| Source | `src/models/prep_batch.rs:32-60` |

### `BatchStatus`

| Item | Value |
| --- | --- |
| Shape | `enum BatchStatus { Planned, InProgress, Completed, Cancelled }` |
| Stored labels | `planned`, `in_progress`, `completed`, `cancelled` |
| Method | `as_str(self) -> &'static str` |
| Traits | `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Serialize`, `Deserialize`, `Enum` |
| Source | `src/models/prep_batch.rs:6-30` |

### `BatchMovement`

| Item | Value |
| --- | --- |
| Shape | `#[model(table = "manggagedong_batch_movements")] pub struct BatchMovement` |
| Fields | `id`, `batch_id`, `item_id`, `quantity: i64` (signed), `kind: BatchMovementKind`, `movement_id: Option<i64>`, `created_at` |
| Source | `src/models/batch_movement.rs:26-43` |

### `BatchMovementKind`

| Item | Value |
| --- | --- |
| Shape | `enum BatchMovementKind { PrepIn, PrepOut }` |
| Stored labels | `prep_in`, `prep_out` |
| Method | `as_str(self) -> &'static str` |
| Source | `src/models/batch_movement.rs:6-24` |

### `Fulfillment`

| Item | Value |
| --- | --- |
| Shape | `#[model(table = "manggagedong_fulfillments")] pub struct Fulfillment` |
| Fields | `id`, `key`, `recipe_id`, `order_key`, `order_line_id`, `outlet_key`, `quantity`, `status: FulfillmentStatus`, `created_at`, `updated_at` |
| Default | `status` is `Done` |
| Source | `src/models/fulfillment.rs:26-50` |

### `FulfillmentStatus`

| Item | Value |
| --- | --- |
| Shape | `enum FulfillmentStatus { Done, Reversed }` |
| Stored labels | `done`, `reversed` |
| Method | `as_str(self) -> &'static str` |
| Source | `src/models/fulfillment.rs:6-24` |

### `FulfillmentLine`

| Item | Value |
| --- | --- |
| Shape | `#[model(table = "manggagedong_fulfillment_lines")] pub struct FulfillmentLine` |
| Fields | `id`, `fulfillment_id`, `item_id`, `quantity: i64` (positive), `movement_id: Option<i64>`, `created_at` |
| Source | `src/models/fulfillment_line.rs:4-19` |

### `Waste`

| Item | Value |
| --- | --- |
| Shape | `#[model(table = "manggagedong_waste")] pub struct Waste` |
| Fields | `id`, `key`, `item_id`, `quantity`, `outlet_key`, `reason: WasteReason`, `reference: Option<String>`, `movement_id: Option<i64>`, `created_at` |
| Source | `src/models/waste.rs:32-53` |

### `WasteReason`

| Item | Value |
| --- | --- |
| Shape | `enum WasteReason { Expired, Damaged, Spillage, Test }` |
| Stored labels | `expired`, `damaged`, `spillage`, `test` |
| Method | `as_str(self) -> &'static str` |
| Source | `src/models/waste.rs:6-30` |

## Input types

### `NewBatch`

| Item | Value |
| --- | --- |
| Shape | `pub struct NewBatch` with public fields |
| Constructor | `NewBatch::new(key, recipe_id, output_quantity, outlet_key)` |
| Defaults | `reference` `None` |
| Builder | `reference(impl Into<String>)` |
| Source | `src/support/types/new_batch.rs:1-32` |

### `FulfillOrderLine`

| Item | Value |
| --- | --- |
| Shape | `pub struct FulfillOrderLine` with public fields |
| Constructor | `FulfillOrderLine::new(key, recipe_id, order_key, order_line_id, outlet_key, quantity)` |
| Source | `src/support/types/fulfill_order_line.rs:1-36` |

### `NewWaste`

| Item | Value |
| --- | --- |
| Shape | `pub struct NewWaste` with public fields |
| Constructor | `NewWaste::new(key, item_id, quantity, outlet_key, reason)` |
| Defaults | `reference` `None` |
| Builder | `reference(impl Into<String>)` |
| Source | `src/support/types/new_waste.rs:1-43` |

### `BatchResult`

| Item | Value |
| --- | --- |
| Shape | `pub struct BatchResult { pub batch: PrepBatch, pub movements: Vec<BatchMovement> }` |
| Traits | `Debug` |
| Source | `src/support/types/batch_result.rs:1-10` |

## Service

| Item | Value |
| --- | --- |
| Shape | `pub struct Kitchen;` |
| Traits | `Clone`, `Copy`, `Debug`, `Default` |
| Constructor | `Kitchen::new() -> Self` |
| Source | `src/services/kitchen/mod.rs:19-28` |

## Methods

| Method | Signature | Returns | Failures | Source |
| --- | --- | --- | --- | --- |
| `plan` | `(&self, NewBatch) -> ManggaResult<PrepBatch>` | planned batch | `InvalidKey`, `InvalidOutlet`, `InvalidQuantity`, `RecipeNotFound`, `Recipe`, `ItemNotFound`, `MissingLedgerKey`, `OutputUnitMismatch`, `DuplicateKey`, `Database` | `src/services/kitchen/plan.rs:15` |
| `start` | `(&self, i64) -> ManggaResult<PrepBatch>` | in-progress batch | `BatchNotFound`, `InvalidBatchStatus`, `Database` | `src/services/kitchen/start.rs:15` |
| `complete` | `(&self, i64, &str) -> ManggaResult<BatchResult>` | completed batch and movements | `BatchNotFound`, `InvalidBatchStatus`, `Recipe`, `ItemNotFound`, `MissingLedgerKey`, `InvalidQuantity`, `Ledger`, `Database` | `src/services/kitchen/complete.rs:21` |
| `cancel` | `(&self, i64) -> ManggaResult<PrepBatch>` | cancelled batch | `BatchNotFound`, `InvalidBatchStatus`, `Database` | `src/services/kitchen/cancel.rs:14` |
| `fulfill` | `(&self, FulfillOrderLine) -> ManggaResult<Fulfillment>` | done fulfillment | `InvalidKey`, `InvalidOutlet`, `InvalidQuantity`, `RecipeNotFound`, `Recipe`, `ItemNotFound`, `MissingLedgerKey`, `Ledger`, `Database` | `src/services/kitchen/fulfill.rs:17` |
| `reverse_fulfillment` | `(&self, i64) -> ManggaResult<()>` | nothing | `FulfillmentNotFound`, `ItemNotFound`, `MissingLedgerKey`, `Ledger`, `Database` | `src/services/kitchen/reverse_fulfillment.rs:14` |
| `record_waste` | `(&self, NewWaste) -> ManggaResult<Waste>` | waste row | `InvalidKey`, `InvalidOutlet`, `InvalidQuantity`, `ItemNotFound`, `MissingLedgerKey`, `Ledger`, `Database` | `src/services/kitchen/record_waste.rs:16` |
| `find_batch` | `(&self, i64) -> ManggaResult<Option<PrepBatch>>` | batch or `None` | `Database` | `src/services/kitchen/find.rs:8` |
| `batch_movements` | `(&self, i64) -> ManggaResult<Vec<BatchMovement>>` | movements by ID | `Database` | `src/services/kitchen/find.rs:13` |
| `find_fulfillment` | `(&self, i64) -> ManggaResult<Option<Fulfillment>>` | fulfillment or `None` | `Database` | `src/services/kitchen/find.rs:22` |
| `fulfillment_lines` | `(&self, i64) -> ManggaResult<Vec<FulfillmentLine>>` | lines by ID | `Database` | `src/services/kitchen/find.rs:30` |
| `find_waste` | `(&self, i64) -> ManggaResult<Option<Waste>>` | waste or `None` | `Database` | `src/services/kitchen/find.rs:39` |
| `find_batch_by_id` | `(&self, BatchId) -> ManggaResult<Option<PrepBatch>>` | batch or `None` | `Database` | `src/services/kitchen/integration.rs:9` |
| `batch_for` | `(&self, &impl HasBatch) -> ManggaResult<Option<PrepBatch>>` | batch or `None` | `Database` | `src/services/kitchen/integration.rs:14` |
| `batches_by_ids` | `(&self, &[BatchId]) -> ManggaResult<Vec<PrepBatch>>` | batches by ID | `Database` | `src/services/kitchen/integration.rs:22` |
| `find_fulfillment_by_id` | `(&self, FulfillmentId) -> ManggaResult<Option<Fulfillment>>` | fulfillment or `None` | `Database` | `src/services/kitchen/integration.rs:37` |
| `fulfillment_for` | `(&self, &impl HasFulfillment) -> ManggaResult<Option<Fulfillment>>` | fulfillment or `None` | `Database` | `src/services/kitchen/integration.rs:42` |
| `find_fulfillment_by_key` | `(&self, &str) -> ManggaResult<Option<Fulfillment>>` | fulfillment or `None` | `Database` | `src/services/kitchen/integration.rs:50` |
| `fulfillments_for_order` | `(&self, &str) -> ManggaResult<Vec<Fulfillment>>` | fulfillments by ID | `Database` | `src/services/kitchen/integration.rs:58` |
| `fulfillments_by_ids` | `(&self, &[FulfillmentId]) -> ManggaResult<Vec<Fulfillment>>` | fulfillments by ID | `Database` | `src/services/kitchen/integration.rs:67` |

## Integration surface

| Item | Value | Source |
| --- | --- | --- |
| `BATCH_TABLE` | `"manggagedong_batches"` | `src/integration.rs:6` |
| `BATCH_COLUMN` | `"batch_id"` | `src/integration.rs:8` |
| `FULFILLMENT_TABLE` | `"manggagedong_fulfillments"` | `src/integration.rs:10` |
| `FULFILLMENT_COLUMN` | `"fulfillment_id"` | `src/integration.rs:12` |
| `BatchId` | Newtype over `i64`; `new`, `get`, `From<i64>`, `From<BatchId> for i64` | `src/integration.rs:14-40` |
| `FulfillmentId` | Newtype over `i64`; `new`, `get`, `From<i64>`, `From<FulfillmentId> for i64` | `src/integration.rs:48-74` |
| `HasBatch` | `fn batch_id(&self) -> Option<BatchId>` | `src/integration.rs:42-46` |
| `HasFulfillment` | `fn fulfillment_id(&self) -> Option<FulfillmentId>` | `src/integration.rs:76-80` |
| `batch_column` | `fn(&mut Blueprint)`; nullable `batch_id` plus index, no foreign key | `src/integration.rs:82-86` |
| `fulfillment_column` | `fn(&mut Blueprint)`; nullable `fulfillment_id` plus index, no foreign key | `src/integration.rs:88-92` |

## Event

| Type | Fields | Dispatched by | Source |
| --- | --- | --- | --- |
| `BatchCompleted` | `batch_id: i64`, `outlet_key: String` | `Kitchen::complete`, after commit | `src/events.rs:5-12` |

## Errors

`ManggaError` has 16 variants and no `PartialEq`; `ManggaResult<T>` is
`Result<T, ManggaError>` (`src/error.rs:1-86`). See
[errors-and-pitfalls.md](errors-and-pitfalls.md).

| Variant | Payload |
| --- | --- |
| `InvalidKey` | `{ key: String }` |
| `InvalidOutlet` | `{ key: String }` |
| `InvalidQuantity` | `i64` |
| `DuplicateKey` | `{ key: String }` |
| `BatchNotFound` | `i64` |
| `FulfillmentNotFound` | `i64` |
| `WasteNotFound` | `i64`; never returned |
| `InvalidBatchStatus` | `{ id: i64, status: String, action: String }` |
| `ItemNotFound` | `i64` |
| `MissingLedgerKey` | `i64` |
| `OutputUnitMismatch` | `{ recipe: String, recipe_unit: String, item: String, item_unit: String }` |
| `RecipeNotFound` | `i64` |
| `Recipe` | `PisangError` |
| `Ledger` | `LedgerError` |
| `InvalidExplosion` | none; never returned |
| `Database` | `laravel::Error` |

## Provider

| Item | Value |
| --- | --- |
| Shape | `pub struct ManggagedongServiceProvider;` |
| Implements | `ServiceProvider`; `register` adds `database/migrations` and calls `discover` |
| Source | `src/provider.rs:6-15` |

## Example

```rust,no_run
use manggagedong_laravel::{FulfillOrderLine, Kitchen, ManggaResult};

async fn sell(kitchen: &Kitchen, recipe_id: i64) -> ManggaResult<i64> {
    let fulfillment = kitchen
        .fulfill(FulfillOrderLine::new("order-1:1", recipe_id, "order-1", 1, "kemang", 1))
        .await?;

    Ok(fulfillment.id)
}
```

## Sources

- `src/lib.rs:28-40`: re-exports.
- `src/models/*.rs`: five models and four enums.
- `src/support/types/*.rs`: input and value types.
- `src/services/kitchen/*.rs`: every method.
- `src/integration.rs:1-92`: consumer surface.
- `src/events.rs:1-12`: event.
- `src/error.rs:1-101`: errors and `unpack`.
- `src/provider.rs:1-15`: provider.
