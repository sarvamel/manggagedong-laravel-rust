use crate::models::WasteReason;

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
