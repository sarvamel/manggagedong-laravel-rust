//! The consumer integration surface for production batches.

use laravel::db::schema::Blueprint;

/// The table that stores batches.
pub const BATCH_TABLE: &str = "manggagedong_batches";
/// The reference column a consumer adds for a batch.
pub const BATCH_COLUMN: &str = "batch_id";
/// The table that stores fulfillments.
pub const FULFILLMENT_TABLE: &str = "manggagedong_fulfillments";
/// The reference column a consumer adds for a fulfillment.
pub const FULFILLMENT_COLUMN: &str = "fulfillment_id";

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

/// A typed fulfillment identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FulfillmentId(i64);

impl FulfillmentId {
    /// Wraps a stored fulfillment ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<FulfillmentId> for i64 {
    fn from(id: FulfillmentId) -> Self {
        id.get()
    }
}

impl From<i64> for FulfillmentId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A consumer model that refers to a fulfillment.
pub trait HasFulfillment {
    /// The fulfillment the model refers to, when one is set.
    fn fulfillment_id(&self) -> Option<FulfillmentId>;
}

/// Adds the indexed nullable batch column to a consumer table.
pub fn batch_column(table: &mut Blueprint) {
    table.big_integer(BATCH_COLUMN).nullable();
    table.index([BATCH_COLUMN]);
}

/// Adds the indexed nullable fulfillment column to a consumer table.
pub fn fulfillment_column(table: &mut Blueprint) {
    table.big_integer(FULFILLMENT_COLUMN).nullable();
    table.index([FULFILLMENT_COLUMN]);
}
