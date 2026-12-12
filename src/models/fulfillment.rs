use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Whether a fulfillment still holds its stock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FulfillmentStatus {
    /// The fulfillment consumed stock.
    Done,
    /// A refund returned the stock.
    Reversed,
}

impl FulfillmentStatus {
    /// The name stored in the `status` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Reversed => "reversed",
        }
    }
}

/// A recipe consumed for one order line, without a batch.
#[model(table = "manggagedong_fulfillments")]
pub struct Fulfillment {
    /// The primary key.
    pub id: i64,
    /// The stable fulfillment key.
    pub key: String,
    /// The recipe version used.
    pub recipe_id: i64,
    /// The order key.
    pub order_key: String,
    /// The order line ID.
    pub order_line_id: i64,
    /// The outlet that sold the line.
    pub outlet_key: String,
    /// The number of recipe outputs.
    pub quantity: i64,
    /// The current state.
    #[default]
    pub status: FulfillmentStatus,
    /// When the fulfillment was created.
    pub created_at: Timestamp,
    /// When the fulfillment was last updated.
    pub updated_at: Timestamp,
}
