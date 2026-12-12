use jambubiji_laravel::{ApplyStock, Ledger};
use laravel::db::{self, Transaction};
use laravel::model::{create, update};
use laravel::time::Timestamp;
use pisangambon_laravel::Recipes;

use crate::error::{ManggaError, ManggaResult};
use crate::events::BatchCompleted;
use crate::models::{BatchMovement, BatchMovementKind, BatchStatus};
use crate::support::{BatchResult, normalize_key};

use super::{Kitchen, item, ledger_key, location, lock_batch};

impl Kitchen {
    /// Completes an in-progress batch and writes its ledger movements.
    ///
    /// The whole completion is one outer transaction. Materials leave the
    /// outlet with kind `prep_out`; the output enters with kind `prep_in`.
    /// Completing an already completed batch returns the stored result without
    /// writing again.
    pub async fn complete(&self, batch_id: i64, idempotency_key: &str) -> ManggaResult<BatchResult> {
        let prefix = normalize_key(idempotency_key)?;

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<BatchResult> {
            let mut batch = lock_batch(batch_id).await?;

            match batch.status {
                BatchStatus::Completed => {
                    let movements = BatchMovement::query()
                        .filter(BatchMovement::batch_id.eq(batch.id))
                        .order_by(BatchMovement::id)
                        .get()
                        .await?;

                    return Ok(BatchResult { batch, movements });
                }
                BatchStatus::Planned | BatchStatus::Cancelled => {
                    return Err(ManggaError::InvalidBatchStatus {
                        id: batch.id,
                        status: batch.status.as_str().to_owned(),
                        action: "complete".to_owned(),
                    }
                    .into());
                }
                BatchStatus::InProgress => {}
            }

            let explosion = Recipes::new()
                .explode(batch.recipe_id, batch.output_quantity, &[], true)
                .await?;

            let reference = format!("batch:{}", batch.key);
            let mut movements = Vec::with_capacity(explosion.lines.len() + 1);

            for line in explosion.lines {
                let ingredient = item(line.item_id).await?;
                let ledger_item = ledger_key(&ingredient)?;

                if line.quantity <= 0 {
                    return Err(ManggaError::InvalidQuantity(line.quantity).into());
                }

                let applied = Ledger::new()
                    .apply(
                        ApplyStock::new(ledger_item, location(&batch.outlet_key), -line.quantity, "prep_out")
                            .reference(reference.as_str())
                            .idempotency_key(format!("{prefix}:out:{}", line.item_id)),
                    )
                    .await?;

                movements.push(
                    create!(BatchMovement {
                        batch_id: batch.id,
                        item_id: line.item_id,
                        quantity: -line.quantity,
                        kind: BatchMovementKind::PrepOut,
                        movement_id: Some(applied.movement.id),
                        ..
                    })
                    .await?,
                );
            }

            let output = item(batch.output_item_id).await?;
            let output_item = ledger_key(&output)?;
            let applied = Ledger::new()
                .apply(
                    ApplyStock::new(
                        output_item,
                        location(&batch.outlet_key),
                        batch.output_quantity,
                        "prep_in",
                    )
                    .reference(reference.as_str())
                    .idempotency_key(format!("{prefix}:in")),
                )
                .await?;

            movements.push(
                create!(BatchMovement {
                    batch_id: batch.id,
                    item_id: batch.output_item_id,
                    quantity: batch.output_quantity,
                    kind: BatchMovementKind::PrepIn,
                    movement_id: Some(applied.movement.id),
                    ..
                })
                .await?,
            );

            let now: Timestamp = laravel::now().into();

            update!(batch {
                status: BatchStatus::Completed,
                completed_at: Some(now)
            })
            .await?;

            Ok(BatchResult { batch, movements })
        })
        .await;

        let result = crate::error::unpack(outcome)?;

        BatchCompleted {
            batch_id: result.batch.id,
            outlet_key: result.batch.outlet_key.clone(),
        }
        .dispatch()
        .await?;

        Ok(result)
    }
}
