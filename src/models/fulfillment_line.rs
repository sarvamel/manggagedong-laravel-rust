use laravel::model::model;
use laravel::time::Timestamp;

/// One ledger movement written by a fulfillment.
#[model(table = "manggagedong_fulfillment_lines")]
pub struct FulfillmentLine {
    /// The primary key.
    pub id: i64,
    /// The fulfillment that wrote the line.
    pub fulfillment_id: i64,
    /// The nanasmadu item ID.
    pub item_id: i64,
    /// The positive quantity in the item's base unit.
    pub quantity: i64,
    /// The jambubiji movement ID.
    pub movement_id: Option<i64>,
    /// When the line was written.
    pub created_at: Timestamp,
}
