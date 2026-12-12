use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Why stock left the kitchen without a sale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WasteReason {
    /// Past its usable date.
    Expired,
    /// Broken or unusable.
    Damaged,
    /// Spilled during handling.
    Spillage,
    /// Used for a quality or recipe test.
    Test,
}

impl WasteReason {
    /// The name stored in the `reason` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Expired => "expired",
            Self::Damaged => "damaged",
            Self::Spillage => "spillage",
            Self::Test => "test",
        }
    }
}

/// Stock removed from the kitchen outside a sale.
#[model(table = "manggagedong_waste")]
pub struct Waste {
    /// The primary key.
    pub id: i64,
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
    /// The jambubiji movement ID.
    pub movement_id: Option<i64>,
    /// When the waste was recorded.
    pub created_at: Timestamp,
}
