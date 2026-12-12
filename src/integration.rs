//! The consumer integration surface for production batches.

use laravel::db::schema::Blueprint;

/// The table that stores batches.
pub const BATCH_TABLE: &str = "manggagedong_batches";
/// The reference column a consumer adds for a batch.
pub const BATCH_COLUMN: &str = "batch_id";

/// A typed batch identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BatchId(i64);

impl BatchId {
    /// Wraps a stored batch ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<BatchId> for i64 {
    fn from(id: BatchId) -> Self {
        id.get()
    }
}

impl From<i64> for BatchId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A consumer model that refers to a batch.
pub trait HasBatch {
    /// The batch the model refers to, when one is set.
    fn batch_id(&self) -> Option<BatchId>;
}

/// Adds the indexed nullable batch column to a consumer table.
pub fn batch_column(table: &mut Blueprint) {
    table.big_integer(BATCH_COLUMN).nullable();
    table.index([BATCH_COLUMN]);
}
