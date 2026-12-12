use crate::models::{BatchMovement, PrepBatch};

/// The batch and the movements written when it completed.
#[derive(Debug)]
pub struct BatchResult {
    /// The completed batch.
    pub batch: PrepBatch,
    /// The movements written by the completion.
    pub movements: Vec<BatchMovement>,
}
