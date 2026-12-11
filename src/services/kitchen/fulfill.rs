use jambubiji_laravel::{ApplyStock, Ledger};
use laravel::db::{self, Transaction};
use laravel::model::create;
use pisangambon_laravel::Recipes;

use crate::error::{ManggaError, ManggaResult};
use crate::models::{Fulfillment, FulfillmentLine, FulfillmentStatus};
use crate::support::{FulfillOrderLine, normalize_key, normalize_outlet, positive};

use super::{Kitchen, item, ledger_key, location, recipe};

impl Kitchen {
    /// Consumes a recipe for one order line and writes `sale` movements.
    ///
    /// Repeating the same fulfillment key returns the existing fulfillment
    /// without consuming stock again.
    pub async fn fulfill(&self, input: FulfillOrderLine) -> ManggaResult<Fulfillment> {
        let key = normalize_key(&input.key)?;
        let order_key = normalize_key(&input.order_key)?;
        let outlet_key = normalize_outlet(&input.outlet_key)?;
        let quantity = positive(input.quantity)?;

        if input.order_line_id <= 0 {
            return Err(ManggaError::InvalidQuantity(input.order_line_id));
        }

        if let Some(existing) = Fulfillment::query()
            .filter(Fulfillment::key.eq(key.as_str()))
            .first()
            .await?
        {
            return Ok(existing);
        }

        let recipe = recipe(input.recipe_id).await?;
        let prefix = format!("manggagedong:fulfill:{key}");

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<Fulfillment> {
            if let Some(existing) = Fulfillment::query()
                .filter(Fulfillment::key.eq(key.as_str()))
                .first()
                .await?
            {
                return Ok(existing);
            }

            let explosion = Recipes::new().explode(recipe.id, quantity, &[], true).await?;

            let fulfillment = create!(Fulfillment {
                key,
                recipe_id: recipe.id,
                order_key,
                order_line_id: input.order_line_id,
                outlet_key,
                quantity,
                status: FulfillmentStatus::Done,
                ..
            })
            .await?;

            for line in explosion.lines {
                if line.quantity <= 0 {
                    return Err(ManggaError::InvalidQuantity(line.quantity).into());
                }

                let ingredient = item(line.item_id).await?;
                let ledger_item = ledger_key(&ingredient)?;
                let applied = Ledger::new()
                    .apply(
                        ApplyStock::new(ledger_item, location(&fulfillment.outlet_key), -line.quantity, "sale")
                            .reference(format!("order:{}", fulfillment.order_key))
                            .idempotency_key(format!("{prefix}:line:{}", line.item_id)),
                    )
                    .await?;

                create!(FulfillmentLine {
                    fulfillment_id: fulfillment.id,
                    item_id: line.item_id,
                    quantity: line.quantity,
                    movement_id: Some(applied.movement.id),
                    ..
                })
                .await?;
            }

            Ok(fulfillment)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
