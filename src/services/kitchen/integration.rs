use crate::error::ManggaResult;
use crate::integration::{BatchId, HasBatch};
use crate::models::PrepBatch;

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
}
