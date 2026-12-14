# Recipes

Scope: complete tasks with `manggagedong-laravel`. Version: `0.1.2` (`53e46c5`). Mirrors:
`docs/usage.md`.

## Prepare a plannable recipe

`plan` needs a recipe whose output unit equals the output item's base unit, and an output item
with a `ledger_key`. With Nanasmadu and Pisangambon:

```rust,no_run
use manggagedong_laravel::ManggaResult;
use nanasmadu_laravel::{Catalog, NewItem, NewProduct, StockMode};
use pisangambon_laravel::{NewRecipe, NewRecipeLine, Recipes};

async fn fixture(water_key: &str) -> ManggaResult<i64> {
    let water = Catalog::new()
        .create_item(NewItem::ingredient("water", "Water", "ml", water_key))
        .await
        .map_err(|error| manggagedong_laravel::ManggaError::Database(error.into()))?;

    let drink = Catalog::new()
        .create_item(NewItem::product("cold-brew", "Cold Brew", "ml").ledger_key("stock:cold-brew"))
        .await
        .map_err(|error| manggagedong_laravel::ManggaError::Database(error.into()))?;

    Catalog::new()
        .create_product(NewProduct::new(drink.id, "Coffee", StockMode::Stocked))
        .await
        .map_err(|error| manggagedong_laravel::ManggaError::Database(error.into()))?;

    let recipe = Recipes::new()
        .create_version(
            NewRecipe::new("cold-brew", "Cold Brew", drink.id, 1_000, "ml")
                .line(NewRecipeLine::new(water.id, 1_000, "ml")),
        )
        .await
        .map_err(manggagedong_laravel::ManggaError::Recipe)?;

    Ok(recipe.id)
}
```

The product record is not read by this package; it is how Nanasmadu marks the output item as
stocked. The ledger key is what `plan` checks.

## Plan, start, and complete

```rust,no_run
use manggagedong_laravel::{BatchResult, Kitchen, ManggaResult, NewBatch};

async fn produce(kitchen: &Kitchen, recipe_id: i64) -> ManggaResult<BatchResult> {
    let batch = kitchen
        .plan(NewBatch::new("batch-1", recipe_id, 2_000, "kemang"))
        .await?;

    kitchen.start(batch.id).await?;
    kitchen.complete(batch.id, "manggagedong:batch:batch-1:complete").await
}
```

For a 1,000 ml recipe with a 1,000 ml water line, a 2,000 output batch, and 3,000 ml of seeded
water, the result is 1,000 ml water and 2,000 ml cold brew
(`tests/kitchen.rs:76-113`).

## Replay a completion

```rust,no_run
use manggagedong_laravel::{BatchResult, Kitchen, ManggaResult};

async fn retry(kitchen: &Kitchen, batch_id: i64) -> ManggaResult<BatchResult> {
    kitchen.complete(batch_id, "manggagedong:batch:batch-1:complete").await
}
```

A completed batch returns the stored movements in ID order; no ledger call and no event
dispatch happens. The key matters only for the first successful completion
(`src/services/kitchen/complete.rs:27-36`).

## Cancel a planned batch

```rust,no_run
use manggagedong_laravel::{Kitchen, ManggaResult, PrepBatch};

async fn stop(kitchen: &Kitchen, batch_id: i64) -> ManggaResult<PrepBatch> {
    kitchen.cancel(batch_id).await
}
```

Cancelling a cancelled batch returns it unchanged. A started batch cannot be cancelled; the test
at `tests/kitchen.rs:295-310` asserts the row stays `in_progress`.

## Choose a recipe version

There is no variant parameter in this package. A batch and a fulfillment point at a recipe
version ID. If the application has variant-specific recipes, resolve the version before calling:

```rust,no_run
use manggagedong_laravel::{Kitchen, ManggaResult, NewBatch};
use pisangambon_laravel::Recipes;

async fn plan_for(
    kitchen: &Kitchen,
    product: i64,
    variant: Option<i64>,
) -> ManggaResult<manggagedong_laravel::PrepBatch> {
    let recipe = Recipes::new()
        .require(product, variant, laravel::now().into())
        .await
        .map_err(manggagedong_laravel::ManggaError::Recipe)?;

    kitchen.plan(NewBatch::new("batch-1", recipe.id, 1, "kemang")).await
}
```

`require` is available at `0.1.0` and later; it returns `RecipeNotFound` instead of `None`.

## Fulfill one order line

```rust,no_run
use manggagedong_laravel::{FulfillOrderLine, Fulfillment, Kitchen, ManggaResult};

async fn sell(kitchen: &Kitchen, recipe_id: i64) -> ManggaResult<Fulfillment> {
    kitchen
        .fulfill(FulfillOrderLine::new("order-1:1", recipe_id, "order-1", 1, "kemang", 2))
        .await
}
```

The fulfillment deducts the ingredients for two recipe outputs. It does not deduct the sold
product. The returned row is `Done`; `find_fulfillment(fulfillment.id)` reads it back.

## Replay a fulfillment

```rust,no_run
use manggagedong_laravel::{FulfillOrderLine, Kitchen, ManggaResult};

async fn retry(
    kitchen: &Kitchen,
    recipe_id: i64,
) -> ManggaResult<manggagedong_laravel::Fulfillment> {
    kitchen
        .fulfill(FulfillOrderLine::new("order-1:1", recipe_id, "order-1", 1, "kemang", 2))
        .await
}
```

The existing row is returned before the recipe is loaded, so a replay succeeds even if the
recipe has since been deactivated (`src/services/kitchen/fulfill.rs:27-35`).

## Reverse a fulfillment

```rust,no_run
use manggagedong_laravel::{Kitchen, ManggaResult};

async fn refund(kitchen: &Kitchen, fulfillment_id: i64) -> ManggaResult<()> {
    kitchen.reverse_fulfillment(fulfillment_id).await
}
```

The reversal credits each stored line, so it is stable against later recipe changes. Reversing
twice returns `Ok(())` and credits nothing the second time
(`tests/kitchen.rs:137-145`).

## Record waste

```rust,no_run
use manggagedong_laravel::{Kitchen, ManggaResult, NewWaste, Waste, WasteReason};

async fn spill(kitchen: &Kitchen, item_id: i64) -> ManggaResult<Waste> {
    kitchen
        .record_waste(
            NewWaste::new("waste-1", item_id, 10, "kemang", WasteReason::Spillage)
                .reference("closing:2026-12-14"),
        )
        .await
}
```

`quantity` is in the item's base unit. The reference is optional; without it the ledger
reference is `waste:{key}` (`src/services/kitchen/record_waste.rs:27`).

## Handle insufficient stock

```rust,no_run
use jambubiji_laravel::LedgerError;
use manggagedong_laravel::{FulfillOrderLine, Kitchen, ManggaError, ManggaResult};

async fn sell(kitchen: &Kitchen, recipe_id: i64) -> ManggaResult<()> {
    match kitchen
        .fulfill(FulfillOrderLine::new("order-1:1", recipe_id, "order-1", 1, "kemang", 2))
        .await
    {
        Ok(_) => Ok(()),
        Err(ManggaError::Ledger(LedgerError::InsufficientBalance(item, location, wanted, left))) => {
            eprintln!("{item} at {location}: wanted {wanted}, available {left}");
            Ok(())
        }
        Err(error) => Err(error),
    }
}
```

The transaction rolls back, so no fulfillment row and no partial movement remains
(`tests/kitchen.rs:196-219`).

## Read a batch and its movements

```rust,no_run
use manggagedong_laravel::{BatchMovement, Kitchen, ManggaResult, PrepBatch};

async fn history(kitchen: &Kitchen, batch_id: i64) -> ManggaResult<(Option<PrepBatch>, Vec<BatchMovement>)> {
    let batch = kitchen.find_batch(batch_id).await?;
    let movements = kitchen.batch_movements(batch_id).await?;

    Ok((batch, movements))
}
```

Both reads return `Ok` for an unknown batch; `movements` is empty. The order is by movement ID,
which is write order.

## Load several batches by typed ID

```rust,no_run
use manggagedong_laravel::{BatchId, Kitchen, ManggaResult, PrepBatch};

async fn load(kitchen: &Kitchen, ids: &[i64]) -> ManggaResult<Vec<PrepBatch>> {
    let typed: Vec<BatchId> = ids.iter().copied().map(BatchId::new).collect();
    kitchen.batches_by_ids(&typed).await
}
```

`batches_by_ids` returns an empty vector for an empty slice, orders by ID, and collapses
duplicate IDs (`src/services/kitchen/integration.rs:22-34`).

## Refer to a fulfillment from a consumer table

```rust,no_run
use laravel::db::schema::Blueprint;
use manggagedong_laravel::{FulfillmentId, HasFulfillment, fulfillment_column};

fn receipts(table: &mut Blueprint) {
    table.id();
    fulfillment_column(table);
    table.timestamps();
}

struct Receipt {
    fulfillment_id: Option<i64>,
}

impl HasFulfillment for Receipt {
    fn fulfillment_id(&self) -> Option<FulfillmentId> {
        self.fulfillment_id.map(FulfillmentId::new)
    }
}
```

`fulfillment_column` adds a nullable indexed `fulfillment_id` and no foreign key. Combine it
with `fulfillment_for` for a typed lookup (`src/services/kitchen/integration.rs:42-47`).

## Find fulfillments for an order

```rust,no_run
use manggagedong_laravel::{Fulfillment, Kitchen, ManggaResult};

async fn order_lines(kitchen: &Kitchen, order_key: &str) -> ManggaResult<Vec<Fulfillment>> {
    kitchen.fulfillments_for_order(order_key).await
}
```

The order key is trimmed and matched exactly; it is case-sensitive and not normalized beyond
trim (`src/services/kitchen/integration.rs:58-64`).

## Render a status

```rust,no_run
use manggagedong_laravel::BatchStatus;

fn label(status: BatchStatus) -> &'static str {
    status.as_str()
}
```

`as_str` returns the stored label and is stable for display and tests
(`src/models/prep_batch.rs:20-30`).

## Sources

- `docs/usage.md`: canonical recipes.
- `src/services/kitchen/*.rs`: every method.
- `tests/kitchen.rs:23-310`: verified behavior.
- `tests/integration.rs:52-141`: typed-ID surface.
