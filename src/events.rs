//! Batch events dispatched after the write commits.

use laravel::event::Event;

/// A production batch completed and wrote its ledger movements.
#[derive(Clone, Debug, Event)]
pub struct BatchCompleted {
    /// The completed batch.
    pub batch_id: i64,
    /// The outlet that owns the batch.
    pub outlet_key: String,
}
