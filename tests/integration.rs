//! Contract test for the consumer integration surface.

mod common;

use laravel::Application;

use manggagedong_laravel::{BATCH_COLUMN, BATCH_TABLE, BatchId, HasBatch, Kitchen, NewBatch};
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

#[laravel::test(app = common::create)]
async fn resolves_a_batch_through_the_consumer_trait(_app: Application) -> laravel::Result<()> {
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
