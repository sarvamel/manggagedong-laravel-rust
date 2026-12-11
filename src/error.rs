/// A `Result` whose error is [`ManggaError`].
pub type ManggaResult<T> = Result<T, ManggaError>;

/// Why a kitchen operation did not succeed.
#[derive(Clone, Debug, thiserror::Error)]
pub enum ManggaError {
    /// A key was empty, longer than 150 bytes, or contained whitespace.
    #[error("invalid key `{key}`")]
    InvalidKey {
        /// The rejected key.
        key: String,
    },
    /// An outlet key was empty, too long, or contained whitespace.
    #[error("invalid outlet key `{key}`")]
    InvalidOutlet {
        /// The rejected outlet key.
        key: String,
    },
    /// A quantity was zero or negative.
    #[error("invalid quantity {0}")]
    InvalidQuantity(i64),
    /// The key already belongs to another row.
    #[error("key `{key}` already exists")]
    DuplicateKey {
        /// The duplicate key.
        key: String,
    },
    /// No batch has this ID.
    #[error("batch {0} does not exist")]
    BatchNotFound(i64),
    /// No fulfillment has this ID.
    #[error("fulfillment {0} does not exist")]
    FulfillmentNotFound(i64),
    /// No waste record has this ID.
    #[error("waste {0} does not exist")]
    WasteNotFound(i64),
    /// The batch is not in a state that allows the action.
    #[error("batch {id} is {status} and cannot {action}")]
    InvalidBatchStatus {
        /// The batch ID.
        id: i64,
        /// The current status.
        status: String,
        /// The rejected action.
        action: String,
    },
    /// No item has this ID.
    #[error("item {0} does not exist")]
    ItemNotFound(i64),
    /// An item that must move stock has no ledger key.
    #[error("item {0} has no ledger key")]
    MissingLedgerKey(i64),
    /// A recipe's output unit differs from the output item's base unit.
    #[error("recipe `{recipe}` outputs {recipe_unit}, but item `{item}` uses {item_unit}")]
    OutputUnitMismatch {
        /// The recipe key.
        recipe: String,
        /// The recipe output unit.
        recipe_unit: String,
        /// The item key.
        item: String,
        /// The item base unit.
        item_unit: String,
    },
    /// No recipe has this ID.
    #[error("recipe {0} does not exist")]
    RecipeNotFound(i64),
    /// The recipe package failed.
    #[error("the recipe failed: {0}")]
    Recipe(#[from] pisangambon_laravel::PisangError),
    /// The ledger package failed.
    #[error("the ledger failed: {0}")]
    Ledger(#[from] jambubiji_laravel::LedgerError),
    /// This package's own extra validation failed.
    #[error("the recipe output does not match the batch quantity")]
    InvalidExplosion,
    /// The framework failed.
    #[error("the kitchen store failed: {0}")]
    Database(laravel::Error),
}

impl From<laravel::Error> for ManggaError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}

pub(crate) fn unpack<T>(outcome: laravel::Result<T>) -> ManggaResult<T> {
    outcome.map_err(|error| {
        if let Some(error) = error.downcast_ref::<ManggaError>() {
            return error.clone();
        }
        if let Some(error) = error.downcast_ref::<pisangambon_laravel::PisangError>() {
            return ManggaError::Recipe(error.clone());
        }
        if let Some(error) = error.downcast_ref::<jambubiji_laravel::LedgerError>() {
            return ManggaError::Ledger(error.clone());
        }
        ManggaError::Database(error)
    })
}
