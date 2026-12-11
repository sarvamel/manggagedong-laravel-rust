use jambubiji_laravel::{ApplyStock, Ledger};
use laravel::db::{self, Transaction};
use laravel::model::update;

use crate::error::{ManggaError, ManggaResult};
use crate::models::{Fulfillment, FulfillmentLine, FulfillmentStatus};

use super::{Kitchen, item, ledger_key, location};

impl Kitchen {
    /// Returns the stock of a fulfillment and marks it reversed.
    ///
    /// Reversing an already reversed fulfillment does nothing.
    pub async fn reverse_fulfillment(&self, fulfillment_id: i64) -> ManggaResult<()> {
        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<()> {
            let mut fulfillment = Fulfillment::query()
                .filter(Fulfillment::id.eq(fulfillment_id))
                .lock_for_update()
                .first()
                .await?
                .ok_or(ManggaError::FulfillmentNotFound(fulfillment_id))?;

            if fulfillment.status == FulfillmentStatus::Reversed {
                return Ok(());
            }

            let lines = FulfillmentLine::query()
                .filter(FulfillmentLine::fulfillment_id.eq(fulfillment.id))
                .order_by(FulfillmentLine::id)
                .get()
                .await?;

            for line in lines {
                let ingredient = item(line.item_id).await?;
                let ledger_item = ledger_key(&ingredient)?;

                Ledger::new()
                    .apply(
                        ApplyStock::new(ledger_item, location(&fulfillment.outlet_key), line.quantity, "refund")
                            .reference(format!("fulfillment:{}", fulfillment.key))
                            .idempotency_key(format!(
                                "manggagedong:fulfill:{}:reverse:{}",
                                fulfillment.key, line.item_id
                            )),
                    )
                    .await?;
            }

            update!(fulfillment {
                status: FulfillmentStatus::Reversed
            })
            .await?;

            Ok(())
        })
        .await;

        crate::error::unpack(outcome)
    }
}
