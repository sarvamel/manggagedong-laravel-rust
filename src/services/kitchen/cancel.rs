use laravel::db::{self, Transaction};
use laravel::model::update;

use crate::error::{ManggaError, ManggaResult};
use crate::models::{BatchStatus, PrepBatch};

use super::{Kitchen, lock_batch};

impl Kitchen {
    /// Cancels a planned batch.
    ///
    /// A batch that already started cannot be cancelled. Cancelling a cancelled
    /// batch returns it unchanged.
    pub async fn cancel(&self, batch_id: i64) -> ManggaResult<PrepBatch> {
        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<PrepBatch> {
            let mut batch = lock_batch(batch_id).await?;

            match batch.status {
                BatchStatus::Planned => {}
                BatchStatus::Cancelled => return Ok(batch),
                BatchStatus::InProgress | BatchStatus::Completed => {
                    return Err(ManggaError::InvalidBatchStatus {
                        id: batch.id,
                        status: batch.status.as_str().to_owned(),
                        action: "cancel".to_owned(),
                    }
                    .into());
                }
            }

            update!(batch {
                status: BatchStatus::Cancelled
            })
            .await?;

            Ok(batch)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
