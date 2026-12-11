use jambubiji_laravel::{ApplyStock, Ledger};
use laravel::db::{self, Transaction};
use laravel::model::create;

use crate::error::ManggaResult;
use crate::models::Waste;
use crate::support::{NewWaste, normalize_key, normalize_outlet, normalize_reference, positive};

use super::{Kitchen, item, ledger_key, location};

impl Kitchen {
    /// Removes stock as waste and writes a `waste` movement.
    ///
    /// Repeating the same waste key returns the existing record without
    /// removing stock again.
    pub async fn record_waste(&self, input: NewWaste) -> ManggaResult<Waste> {
        let key = normalize_key(&input.key)?;
        let outlet_key = normalize_outlet(&input.outlet_key)?;
        let quantity = positive(input.quantity)?;
        let reference = normalize_reference(input.reference.as_deref())?;
        let reason = input.reason;

        if let Some(existing) = Waste::query().filter(Waste::key.eq(key.as_str())).first().await? {
            return Ok(existing);
        }

        let waste_reference = reference.clone().unwrap_or_else(|| format!("waste:{key}"));
        let prefix = format!("manggagedong:waste:{key}");

        let outcome = db::transaction(async move |_tx: &mut Transaction<'_>| -> laravel::Result<Waste> {
            if let Some(existing) = Waste::query().filter(Waste::key.eq(key.as_str())).first().await? {
                return Ok(existing);
            }

            let ingredient = item(input.item_id).await?;
            let ledger_item = ledger_key(&ingredient)?;

            let applied = Ledger::new()
                .apply(
                    ApplyStock::new(ledger_item, location(&outlet_key), -quantity, "waste")
                        .reference(waste_reference.as_str())
                        .idempotency_key(prefix),
                )
                .await?;

            create!(Waste {
                key,
                item_id: input.item_id,
                quantity,
                outlet_key,
                reason,
                reference,
                movement_id: Some(applied.movement.id),
                ..
            })
            .await
        })
        .await;

        crate::error::unpack(outcome)
    }
}
