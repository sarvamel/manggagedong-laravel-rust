//! Contract test for the consumer integration surface.

mod common;

use jambubiji_laravel::{ApplyStock, Ledger};
use laravel::Application;

use manggagedong_laravel::{
    BATCH_COLUMN, BATCH_TABLE, BatchId, FULFILLMENT_COLUMN, FULFILLMENT_TABLE, FulfillOrderLine, FulfillmentId,
    HasBatch, HasFulfillment, Kitchen, NewBatch,
};
use nanasmadu_laravel::{Catalog, NewItem};
use pisangambon_laravel::{NewRecipe, NewRecipeLine, Recipes};

struct ConsumerOrderLine {
    batch_id: Option<i64>,
}

impl HasBatch for ConsumerOrderLine {
    fn batch_id(&self) -> Option<BatchId> {
        self.batch_id.map(BatchId::new)
    }
}

struct ConsumerFulfillmentRow {
    fulfillment_id: Option<i64>,
}

impl HasFulfillment for ConsumerFulfillmentRow {
    fn fulfillment_id(&self) -> Option<FulfillmentId> {
        self.fulfillment_id.map(FulfillmentId::new)
    }
}

async fn latte_recipe() -> laravel::Result<pisangambon_laravel::Recipe> {
    let water = Catalog::new()
        .create_item(NewItem::ingredient("water", "Water", "ml", "stock:water"))
        .await?;
    let latte = Catalog::new()
        .create_item(NewItem::product("latte", "Latte", "ml").ledger_key("stock:latte"))
        .await?;
    let recipe = Recipes::new()
        .create_version(
            NewRecipe::new("latte", "Latte", latte.id, 1_000, "ml").line(NewRecipeLine::new(water.id, 1_000, "ml")),
        )
        .await?;
    Recipes::new().activate(recipe.id).await?;

    Ok(recipe)
}

#[laravel::test(app = common::create)]
async fn resolves_a_batch_through_the_consumer_trait(_app: Application) -> laravel::Result<()> {
    let recipe = latte_recipe().await?;

    let batch = Kitchen::new()
        .plan(NewBatch::new("batch-1", recipe.id, 2_000, "kemang"))
        .await?;

    let line = ConsumerOrderLine {
        batch_id: Some(batch.id),
    };

    assert_eq!(
        Kitchen::new().batch_for(&line).await?.expect("batch for owner").id,
        batch.id
    );
    assert_eq!(
        Kitchen::new()
            .find_batch_by_id(BatchId::new(batch.id))
            .await?
            .expect("batch by typed ID")
            .id,
        batch.id
    );
    assert_eq!(Kitchen::new().batches_by_ids(&[BatchId::new(batch.id)]).await?.len(), 1);
    assert_eq!(BATCH_TABLE, "manggagedong_batches");
    assert_eq!(BATCH_COLUMN, "batch_id");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn resolves_a_fulfillment_by_key_and_typed_id(_app: Application) -> laravel::Result<()> {
    let recipe = latte_recipe().await?;

    Ledger::new()
        .apply(ApplyStock::new("stock:water", "outlet:kemang", 2_000, "seed"))
        .await?;

    let fulfillment = Kitchen::new()
        .fulfill(FulfillOrderLine::new(
            "order-1:1",
            recipe.id,
            "order-1",
            1,
            "kemang",
            1_000,
        ))
        .await?;
    let row = ConsumerFulfillmentRow {
        fulfillment_id: Some(fulfillment.id),
    };

    assert_eq!(
        Kitchen::new()
            .find_fulfillment_by_key("order-1:1")
            .await?
            .expect("fulfillment by key")
            .id,
        fulfillment.id
    );
    assert_eq!(
        Kitchen::new()
            .fulfillment_for(&row)
            .await?
            .expect("fulfillment for owner")
            .id,
        fulfillment.id
    );
    assert_eq!(
        Kitchen::new()
            .find_fulfillment_by_id(FulfillmentId::new(fulfillment.id))
            .await?
            .expect("fulfillment by typed ID")
            .id,
        fulfillment.id
    );
    assert_eq!(Kitchen::new().fulfillments_for_order("order-1").await?.len(), 1);
    assert_eq!(
        Kitchen::new()
            .fulfillments_by_ids(&[FulfillmentId::new(fulfillment.id)])
            .await?
            .len(),
        1
    );
    assert_eq!(FULFILLMENT_TABLE, "manggagedong_fulfillments");
    assert_eq!(FULFILLMENT_COLUMN, "fulfillment_id");

    Ok(())
}
