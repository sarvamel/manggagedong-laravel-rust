use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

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
