use crate::error::{ManggaError, ManggaResult};

use crate::models::{BatchMovement, PrepBatch, WasteReason};

const MAX_KEY_BYTES: usize = 150;
const MAX_OUTLET_BYTES: usize = 191;
const MAX_REFERENCE_BYTES: usize = 255;

/// A planned production run.
pub struct NewBatch {
    /// The stable batch key.
    pub key: String,
    /// The recipe version to use.
    pub recipe_id: i64,
    /// The produced quantity in the recipe output unit.
    pub output_quantity: i64,
    /// The outlet that owns the batch.
    pub outlet_key: String,
    /// An external reference.
    pub reference: Option<String>,
}

impl NewBatch {
    /// A batch for `output_quantity` recipe outputs.
    pub fn new(key: impl Into<String>, recipe_id: i64, output_quantity: i64, outlet_key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            recipe_id,
            output_quantity,
            outlet_key: outlet_key.into(),
            reference: None,
        }
    }

    /// Attach an external reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }
}

/// A request to consume a recipe for one order line.
pub struct FulfillOrderLine {
    /// The stable fulfillment key.
    pub key: String,
    /// The recipe version to use.
    pub recipe_id: i64,
    /// The order key.
    pub order_key: String,
    /// The order line ID.
    pub order_line_id: i64,
    /// The outlet that sold the line.
    pub outlet_key: String,
    /// The number of recipe outputs.
    pub quantity: i64,
}

impl FulfillOrderLine {
    /// A fulfillment for `quantity` recipe outputs.
    pub fn new(
        key: impl Into<String>,
        recipe_id: i64,
        order_key: impl Into<String>,
        order_line_id: i64,
        outlet_key: impl Into<String>,
        quantity: i64,
    ) -> Self {
        Self {
            key: key.into(),
            recipe_id,
            order_key: order_key.into(),
            order_line_id,
            outlet_key: outlet_key.into(),
            quantity,
        }
    }
}

/// A request to remove stock as waste.
pub struct NewWaste {
    /// The stable waste key.
    pub key: String,
    /// The nanasmadu item ID.
    pub item_id: i64,
    /// The positive quantity in the item's base unit.
    pub quantity: i64,
    /// The outlet that owns the stock.
    pub outlet_key: String,
    /// Why the stock left.
    pub reason: WasteReason,
    /// An external reference.
    pub reference: Option<String>,
}

impl NewWaste {
    /// Waste of `quantity` base units.
    pub fn new(
        key: impl Into<String>,
        item_id: i64,
        quantity: i64,
        outlet_key: impl Into<String>,
        reason: WasteReason,
    ) -> Self {
        Self {
            key: key.into(),
            item_id,
            quantity,
            outlet_key: outlet_key.into(),
            reason,
            reference: None,
        }
    }

    /// Attach an external reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }
}

/// The batch and the movements written when it completed.
#[derive(Debug)]
pub struct BatchResult {
    /// The completed batch.
    pub batch: PrepBatch,
    /// The movements written by the completion.
    pub movements: Vec<BatchMovement>,
}

pub(crate) fn normalize_key(value: &str) -> ManggaResult<String> {
    let key = value.trim();

    if key.is_empty() || key.len() > MAX_KEY_BYTES || key.chars().any(char::is_whitespace) {
        return Err(ManggaError::InvalidKey { key: value.to_owned() });
    }

    Ok(key.to_owned())
}

pub(crate) fn normalize_outlet(value: &str) -> ManggaResult<String> {
    let key = value.trim();

    if key.is_empty() || key.len() > MAX_OUTLET_BYTES || key.chars().any(char::is_whitespace) {
        return Err(ManggaError::InvalidOutlet { key: value.to_owned() });
    }

    Ok(key.to_owned())
}

pub(crate) fn normalize_reference(value: Option<&str>) -> ManggaResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let reference = value.trim();

    if reference.is_empty() {
        return Ok(None);
    }

    if reference.len() > MAX_REFERENCE_BYTES {
        return Err(ManggaError::InvalidKey {
            key: reference.to_owned(),
        });
    }

    Ok(Some(reference.to_owned()))
}

pub(crate) fn positive(quantity: i64) -> ManggaResult<i64> {
    if quantity <= 0 {
        return Err(ManggaError::InvalidQuantity(quantity));
    }

    Ok(quantity)
}
