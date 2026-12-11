use laravel::db::{self, Transaction};
use laravel::model::update;
use laravel::time::Timestamp;

use crate::error::{ManggaError, ManggaResult};
use crate::models::{BatchStatus, PrepBatch};

use super::{Kitchen, lock_batch};

impl Kitchen {
    /// Starts a planned batch.
    ///
    /// Starting an already in-progress batch returns it unchanged. A completed
    /// or cancelled batch cannot start.
    pub async fn start(&self, batch_id: i64) -> ManggaResult<PrepBatch> {
        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<PrepBatch> {
            let mut batch = lock_batch(batch_id).await?;

            match batch.status {
                BatchStatus::InProgress => return Ok(batch),
                BatchStatus::Completed | BatchStatus::Cancelled => {
                    return Err(ManggaError::InvalidBatchStatus {
                        id: batch.id,
                        status: batch.status.as_str().to_owned(),
                        action: "start".to_owned(),
                    }
                    .into());
                }
                BatchStatus::Planned => {}
            }

            let now: Timestamp = laravel::now().into();

            update!(batch {
                status: BatchStatus::InProgress,
                started_at: Some(now)
            })
            .await?;

            Ok(batch)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
