use crate::error::ManggaResult;
use crate::integration::{BatchId, FulfillmentId, HasBatch, HasFulfillment};
use crate::models::{Fulfillment, PrepBatch};

use super::Kitchen;

impl Kitchen {
    /// Finds a batch by typed ID.
    pub async fn find_batch_by_id(&self, id: BatchId) -> ManggaResult<Option<PrepBatch>> {
        self.find_batch(id.get()).await
    }

    /// Looks up the batch a consumer model refers to.
    pub async fn batch_for(&self, owner: &impl HasBatch) -> ManggaResult<Option<PrepBatch>> {
        match owner.batch_id() {
            Some(id) => self.find_batch_by_id(id).await,
            None => Ok(None),
        }
    }

    /// Loads several batches in one query.
    pub async fn batches_by_ids(&self, ids: &[BatchId]) -> ManggaResult<Vec<PrepBatch>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(PrepBatch::query()
            .filter(PrepBatch::id.is_in(raw))
            .order_by(PrepBatch::id)
            .get()
            .await?)
    }

    /// Finds a fulfillment by typed ID.
    pub async fn find_fulfillment_by_id(&self, id: FulfillmentId) -> ManggaResult<Option<Fulfillment>> {
        self.find_fulfillment(id.get()).await
    }

    /// Looks up the fulfillment a consumer model refers to.
    pub async fn fulfillment_for(&self, owner: &impl HasFulfillment) -> ManggaResult<Option<Fulfillment>> {
        match owner.fulfillment_id() {
            Some(id) => self.find_fulfillment_by_id(id).await,
            None => Ok(None),
        }
    }

    /// Finds a fulfillment by its stable key.
    pub async fn find_fulfillment_by_key(&self, key: &str) -> ManggaResult<Option<Fulfillment>> {
        Ok(Fulfillment::query()
            .filter(Fulfillment::key.eq(key.trim()))
            .first()
            .await?)
    }

    /// Lists the fulfillments written for an order key in write order.
    pub async fn fulfillments_for_order(&self, order_key: &str) -> ManggaResult<Vec<Fulfillment>> {
        Ok(Fulfillment::query()
            .filter(Fulfillment::order_key.eq(order_key.trim()))
            .order_by(Fulfillment::id)
            .get()
            .await?)
    }

    /// Loads several fulfillments in one query.
    pub async fn fulfillments_by_ids(&self, ids: &[FulfillmentId]) -> ManggaResult<Vec<Fulfillment>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(Fulfillment::query()
            .filter(Fulfillment::id.is_in(raw))
            .order_by(Fulfillment::id)
            .get()
            .await?)
    }
}
