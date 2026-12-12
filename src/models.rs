use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Where a batch is in its lifecycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BatchStatus {
    /// Planned but not started.
    Planned,
    /// Started and not completed.
    InProgress,
    /// Completed and its movements are written.
    Completed,
    /// Cancelled before completion.
    Cancelled,
}

impl BatchStatus {
    /// The name stored in the `status` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
        }
    }
}

/// Which side of a batch a movement records.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BatchMovementKind {
    /// Material added by completing the batch.
    PrepIn,
    /// Material consumed by completing the batch.
    PrepOut,
}

impl BatchMovementKind {
    /// The name stored in the `kind` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PrepIn => "prep_in",
            Self::PrepOut => "prep_out",
        }
    }
}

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

/// A planned production run for one recipe.
#[model(table = "manggagedong_batches")]
pub struct PrepBatch {
    /// The primary key.
    pub id: i64,
    /// The stable batch key.
    pub key: String,
    /// The recipe version used by the batch.
    pub recipe_id: i64,
    /// The item the batch produces.
    pub output_item_id: i64,
    /// The produced quantity in the recipe output unit.
    pub output_quantity: i64,
    /// The outlet that owns the batch.
    pub outlet_key: String,
    /// The current state.
    #[default]
    pub status: BatchStatus,
    /// When production started.
    pub started_at: Option<Timestamp>,
    /// When production completed.
    pub completed_at: Option<Timestamp>,
    /// An external reference.
    pub reference: Option<String>,
    /// When the batch was created.
    pub created_at: Timestamp,
    /// When the batch was last updated.
    pub updated_at: Timestamp,
}

/// One ledger movement written by a batch.
#[model(table = "manggagedong_batch_movements")]
pub struct BatchMovement {
    /// The primary key.
    pub id: i64,
    /// The batch that wrote the movement.
    pub batch_id: i64,
    /// The nanasmadu item ID.
    pub item_id: i64,
    /// The signed quantity in the item's base unit.
    pub quantity: i64,
    /// Whether the movement added or consumed material.
    pub kind: BatchMovementKind,
    /// The jambubiji movement ID.
    pub movement_id: Option<i64>,
    /// When the movement was written.
    pub created_at: Timestamp,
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
