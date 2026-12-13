//! Integration tests for kitchen batches, fulfillments, and waste.

mod common;

use jambubiji_laravel::{ApplyStock, Ledger};
use laravel::Application;

use manggagedong_laravel::{
    BatchStatus, FulfillOrderLine, FulfillmentStatus, Kitchen, ManggaError, NewBatch, NewWaste, WasteReason,
};
use nanasmadu_laravel::{Catalog, NewItem, NewProduct, StockMode};
use pisangambon_laravel::{NewRecipe, NewRecipeLine, Recipes};

const OUTLET: &str = "kemang";

fn kitchen() -> Kitchen {
    Kitchen::new()
}

async fn ingredient(key: &str, unit: &str) -> i64 {
    Catalog::new()
        .create_item(NewItem::ingredient(key, key, unit, format!("stock:{key}")))
        .await
        .expect("ingredient")
        .id
}

async fn product_item(key: &str, unit: &str, ledger: Option<&str>) -> i64 {
    let mut item = NewItem::product(key, key, unit);

    if let Some(ledger) = ledger {
        item = item.ledger_key(ledger);
    }

    Catalog::new().create_item(item).await.expect("product item").id
}

async fn recipe(
    key: &str,
    output_item: i64,
    output_quantity: i64,
    output_unit: &str,
    lines: &[(i64, i64, &str)],
) -> i64 {
    let mut input = NewRecipe::new(key, key, output_item, output_quantity, output_unit);

    for (item_id, quantity, unit) in lines {
        input = input.line(NewRecipeLine::new(*item_id, *quantity, *unit));
    }

    let created = Recipes::new().create_version(input).await.expect("recipe");

    Recipes::new().activate(created.id).await.expect("activate");

    created.id
}

async fn stock(item: &str, quantity: i64) {
    Ledger::new()
        .apply(ApplyStock::new(item, format!("outlet:{OUTLET}"), quantity, "seed"))
        .await
        .expect("seed stock");
}

async fn balance(item: &str) -> i64 {
    let location = format!("outlet:{OUTLET}");
    Ledger::new()
        .balance(item, &location)
        .await
        .expect("balance")
        .expect("balance row")
        .quantity
}

#[laravel::test(app = common::create)]
async fn plans_starts_and_completes_a_batch(_app: Application) -> laravel::Result<()> {
    let water = ingredient("water", "ml").await;
    let cold_brew = product_item("cold-brew", "ml", Some("stock:cold-brew")).await;
    Catalog::new()
        .create_product(NewProduct::new(cold_brew, "Coffee", StockMode::Stocked))
        .await?;
    let recipe_id = recipe("cold-brew", cold_brew, 1_000, "ml", &[(water, 1_000, "ml")]).await;

    stock("stock:water", 3_000).await;

    let batch = kitchen()
        .plan(NewBatch::new("batch-1", recipe_id, 2_000, OUTLET))
        .await?;

    assert_eq!(batch.status, BatchStatus::Planned);

    let started = kitchen().start(batch.id).await?;
    assert_eq!(started.status, BatchStatus::InProgress);

    let result = kitchen()
        .complete(batch.id, "manggagedong:batch:batch-1:complete")
        .await?;

    assert_eq!(result.batch.status, BatchStatus::Completed);
    assert_eq!(result.movements.len(), 2);
    assert_eq!(balance("stock:water").await, 1_000);
    assert_eq!(balance("stock:cold-brew").await, 2_000);

    let again = kitchen()
        .complete(batch.id, "manggagedong:batch:batch-1:complete")
        .await?;

    assert_eq!(again.movements.len(), 2);
    assert_eq!(balance("stock:water").await, 1_000);
    assert_eq!(balance("stock:cold-brew").await, 2_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn fulfillment_consumes_and_reversal_returns_stock(_app: Application) -> laravel::Result<()> {
    let milk = ingredient("milk", "ml").await;
    let latte = product_item("latte", "pcs", None).await;
    let recipe_id = recipe("latte", latte, 1, "pcs", &[(milk, 150, "ml")]).await;

    stock("stock:milk", 1_000).await;

    let fulfillment = kitchen()
        .fulfill(FulfillOrderLine::new("ff-1", recipe_id, "order-1", 1, OUTLET, 2))
        .await?;

    assert_eq!(fulfillment.status, FulfillmentStatus::Done);
    assert_eq!(balance("stock:milk").await, 700);

    let replay = kitchen()
        .fulfill(FulfillOrderLine::new("ff-1", recipe_id, "order-1", 1, OUTLET, 2))
        .await?;

    assert_eq!(replay.id, fulfillment.id);
    assert_eq!(balance("stock:milk").await, 700);

    kitchen().reverse_fulfillment(fulfillment.id).await?;

    let reversed = kitchen().find_fulfillment(fulfillment.id).await?.expect("fulfillment");

    assert_eq!(reversed.status, FulfillmentStatus::Reversed);
    assert_eq!(balance("stock:milk").await, 1_000);

    kitchen().reverse_fulfillment(fulfillment.id).await?;
    assert_eq!(balance("stock:milk").await, 1_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn records_waste_once_per_key(_app: Application) -> laravel::Result<()> {
    let water = ingredient("water-w", "ml").await;

    stock("stock:water-w", 100).await;

    let waste = kitchen()
        .record_waste(NewWaste::new("waste-1", water, 10, OUTLET, WasteReason::Spillage))
        .await?;

    assert_eq!(balance("stock:water-w").await, 90);
    assert_eq!(waste.reason, WasteReason::Spillage);

    let replay = kitchen()
        .record_waste(NewWaste::new("waste-1", water, 10, OUTLET, WasteReason::Spillage))
        .await?;

    assert_eq!(replay.id, waste.id);
    assert_eq!(balance("stock:water-w").await, 90);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn complete_requires_a_started_batch(_app: Application) -> laravel::Result<()> {
    let water = ingredient("water-s", "ml").await;
    let drink = product_item("drink-s", "ml", Some("stock:drink-s")).await;
    Catalog::new()
        .create_product(NewProduct::new(drink, "Coffee", StockMode::Stocked))
        .await?;
    let recipe_id = recipe("drink-s", drink, 1_000, "ml", &[(water, 1_000, "ml")]).await;

    let batch = kitchen()
        .plan(NewBatch::new("batch-s", recipe_id, 1_000, OUTLET))
        .await?;

    let error = kitchen()
        .complete(batch.id, "manggagedong:batch:batch-s:complete")
        .await
        .unwrap_err();

    assert!(matches!(error, ManggaError::InvalidBatchStatus { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn insufficient_stock_rolls_back_the_fulfillment(_app: Application) -> laravel::Result<()> {
    let milk = ingredient("milk-i", "ml").await;
    let latte = product_item("latte-i", "pcs", None).await;
    let recipe_id = recipe("latte-i", latte, 1, "pcs", &[(milk, 150, "ml")]).await;

    let error = kitchen()
        .fulfill(FulfillOrderLine::new("ff-i", recipe_id, "order-i", 1, OUTLET, 2))
        .await
        .unwrap_err();

    assert!(matches!(error, ManggaError::Ledger(_)));

    stock("stock:milk-i", 300).await;

    let fulfillment = kitchen()
        .fulfill(FulfillOrderLine::new("ff-i", recipe_id, "order-i", 1, OUTLET, 2))
        .await?;

    assert_eq!(fulfillment.status, FulfillmentStatus::Done);
    assert_eq!(balance("stock:milk-i").await, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn plan_rejects_a_prepared_output(_app: Application) -> laravel::Result<()> {
    let water = ingredient("water-p", "ml").await;
    let drink = product_item("drink-p", "ml", None).await;
    Catalog::new()
        .create_product(NewProduct::new(drink, "Coffee", StockMode::Prepared))
        .await?;
    let recipe_id = recipe("drink-p", drink, 1_000, "ml", &[(water, 1_000, "ml")]).await;

    let error = kitchen()
        .plan(NewBatch::new("batch-p", recipe_id, 1_000, OUTLET))
        .await
        .unwrap_err();

    assert!(matches!(error, ManggaError::MissingLedgerKey(_)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn plan_rejects_a_unit_mismatch(_app: Application) -> laravel::Result<()> {
    let water = ingredient("water-u", "ml").await;
    let drink = product_item("drink-u", "ml", Some("stock:drink-u")).await;
    Catalog::new()
        .create_product(NewProduct::new(drink, "Coffee", StockMode::Stocked))
        .await?;
    let recipe_id = recipe("drink-u", drink, 1, "pcs", &[(water, 1_000, "ml")]).await;

    let error = kitchen()
        .plan(NewBatch::new("batch-u", recipe_id, 1, OUTLET))
        .await
        .unwrap_err();

    assert!(matches!(error, ManggaError::OutputUnitMismatch { .. }));

    Ok(())
}

async fn planned_batch(key: &str) -> i64 {
    let water = ingredient(&format!("{key}-water"), "ml").await;
    let drink = product_item(&format!("{key}-drink"), "ml", Some(&format!("stock:{key}-drink"))).await;

    Catalog::new()
        .create_product(NewProduct::new(drink, "Coffee", StockMode::Stocked))
        .await
        .expect("product");

    let recipe_id = recipe(key, drink, 1_000, "ml", &[(water, 1_000, "ml")]).await;

    kitchen()
        .plan(NewBatch::new(key, recipe_id, 2_000, OUTLET))
        .await
        .expect("batch")
        .id
}

#[laravel::test(app = common::create)]
async fn cancels_a_planned_batch(_app: Application) -> laravel::Result<()> {
    let batch_id = planned_batch("cancel-1").await;

    let cancelled = kitchen().cancel(batch_id).await?;

    assert_eq!(cancelled.status, BatchStatus::Cancelled);

    let again = kitchen().cancel(batch_id).await?;
    assert_eq!(again.status, BatchStatus::Cancelled);

    let error = kitchen().start(batch_id).await.unwrap_err();

    assert!(matches!(error, ManggaError::InvalidBatchStatus { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn refuses_to_cancel_a_started_batch(_app: Application) -> laravel::Result<()> {
    let batch_id = planned_batch("cancel-2").await;

    kitchen().start(batch_id).await?;

    let error = kitchen().cancel(batch_id).await.unwrap_err();

    assert!(matches!(error, ManggaError::InvalidBatchStatus { .. }));

    let stored = kitchen().find_batch(batch_id).await?.expect("batch");

    assert_eq!(stored.status, BatchStatus::InProgress);

    Ok(())
}
