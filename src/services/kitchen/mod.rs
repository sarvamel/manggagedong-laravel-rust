//! Kitchen batches, fulfillments, and waste.

mod cancel;
mod complete;
mod find;
mod fulfill;
mod integration;
mod plan;
mod record_waste;
mod reverse_fulfillment;
mod start;

use nanasmadu_laravel::{Catalog, Item, ItemId};
use pisangambon_laravel::{Recipe, Recipes};

use crate::error::{ManggaError, ManggaResult};
use crate::models::PrepBatch;

/// Plans batches, completes prep, fulfills orders, and records waste.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kitchen;

impl Kitchen {
    /// A kitchen service with no state.
    pub fn new() -> Self {
        Self
    }
}

pub(crate) async fn item(item_id: i64) -> ManggaResult<Item> {
    Catalog::new()
        .find_item_by_id(ItemId::new(item_id))
        .await
        .map_err(|error| ManggaError::Database(error.into()))?
        .ok_or(ManggaError::ItemNotFound(item_id))
}

pub(crate) async fn recipe(recipe_id: i64) -> ManggaResult<Recipe> {
    Recipes::new()
        .find(recipe_id)
        .await?
        .ok_or(ManggaError::RecipeNotFound(recipe_id))
}

pub(crate) fn ledger_key(item: &Item) -> ManggaResult<String> {
    item.ledger_key.clone().ok_or(ManggaError::MissingLedgerKey(item.id))
}

pub(crate) fn location(outlet_key: &str) -> String {
    format!("outlet:{outlet_key}")
}

pub(crate) async fn lock_batch(batch_id: i64) -> ManggaResult<PrepBatch> {
    PrepBatch::query()
        .filter(PrepBatch::id.eq(batch_id))
        .lock_for_update()
        .first()
        .await?
        .ok_or(ManggaError::BatchNotFound(batch_id))
}
