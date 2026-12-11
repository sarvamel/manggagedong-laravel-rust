use crate::error::ManggaResult;
use crate::models::{BatchMovement, Fulfillment, FulfillmentLine, PrepBatch, Waste};

use super::Kitchen;

impl Kitchen {
    /// Finds a batch by ID.
    pub async fn find_batch(&self, batch_id: i64) -> ManggaResult<Option<PrepBatch>> {
        Ok(PrepBatch::query().filter(PrepBatch::id.eq(batch_id)).first().await?)
    }

    /// Lists the movements of a batch in write order.
    pub async fn batch_movements(&self, batch_id: i64) -> ManggaResult<Vec<BatchMovement>> {
        Ok(BatchMovement::query()
            .filter(BatchMovement::batch_id.eq(batch_id))
            .order_by(BatchMovement::id)
            .get()
            .await?)
    }

    /// Finds a fulfillment by ID.
    pub async fn find_fulfillment(&self, fulfillment_id: i64) -> ManggaResult<Option<Fulfillment>> {
        Ok(Fulfillment::query()
            .filter(Fulfillment::id.eq(fulfillment_id))
            .first()
            .await?)
    }

    /// Lists the ledger lines of a fulfillment.
    pub async fn fulfillment_lines(&self, fulfillment_id: i64) -> ManggaResult<Vec<FulfillmentLine>> {
        Ok(FulfillmentLine::query()
            .filter(FulfillmentLine::fulfillment_id.eq(fulfillment_id))
            .order_by(FulfillmentLine::id)
            .get()
            .await?)
    }

    /// Finds a waste record by ID.
    pub async fn find_waste(&self, waste_id: i64) -> ManggaResult<Option<Waste>> {
        Ok(Waste::query().filter(Waste::id.eq(waste_id)).first().await?)
    }
}
