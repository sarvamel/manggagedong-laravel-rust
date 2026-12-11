use laravel::model::create;

use crate::error::{ManggaError, ManggaResult};
use crate::models::{BatchStatus, PrepBatch};
use crate::support::{NewBatch, normalize_key, normalize_outlet, normalize_reference, positive};

use super::{Kitchen, item, recipe};

impl Kitchen {
    /// Plans a batch for a recipe version.
    ///
    /// The batch starts as `planned`. The output quantity uses the recipe
    /// output unit, and the recipe output unit must match the output item's
    /// base unit so completed stock lands in the ledger in base units.
    pub async fn plan(&self, input: NewBatch) -> ManggaResult<PrepBatch> {
        let key = normalize_key(&input.key)?;
        let outlet_key = normalize_outlet(&input.outlet_key)?;
        let reference = normalize_reference(input.reference.as_deref())?;
        let output_quantity = positive(input.output_quantity)?;
        let recipe = recipe(input.recipe_id).await?;
        let output = item(recipe.output_item_id).await?;

        super::ledger_key(&output)?;

        if recipe.output_unit != output.base_unit {
            return Err(ManggaError::OutputUnitMismatch {
                recipe: recipe.key,
                recipe_unit: recipe.output_unit,
                item: output.key,
                item_unit: output.base_unit,
            });
        }

        if PrepBatch::query()
            .filter(PrepBatch::key.eq(key.as_str()))
            .exists()
            .await?
        {
            return Err(ManggaError::DuplicateKey { key });
        }

        Ok(create!(PrepBatch {
            key,
            recipe_id: recipe.id,
            output_item_id: output.id,
            output_quantity,
            outlet_key,
            status: BatchStatus::Planned,
            started_at: None,
            completed_at: None,
            reference,
            ..
        })
        .await?)
    }
}
