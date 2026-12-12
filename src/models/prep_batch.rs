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
