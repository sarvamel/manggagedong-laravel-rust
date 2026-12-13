//! Kitchen batches, fulfillments, and waste for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! The package stores planned production in `manggagedong_batches`, the movements a
//! batch writes in `manggagedong_batch_movements`, order-line consumption in
//! `manggagedong_fulfillments` and `manggagedong_fulfillment_lines`, and stock loss in
//! `manggagedong_waste`. [`Kitchen`] explodes recipes through `pisangambon` and
//! writes stock through `jambubiji`.
//!
//! ```no_run
//! use laravel::Application;
//! use manggagedong_laravel::ManggagedongServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(ManggagedongServiceProvider);
//!     })
//!     .create();
//! ```

mod error;
mod events;
mod integration;
mod models;
mod provider;
mod services;
mod support;

pub use error::{ManggaError, ManggaResult};
pub use events::BatchCompleted;
pub use integration::{
    BATCH_COLUMN, BATCH_TABLE, BatchId, FULFILLMENT_COLUMN, FULFILLMENT_TABLE, FulfillmentId, HasBatch, HasFulfillment,
    batch_column, fulfillment_column,
};
pub use models::{
    BatchMovement, BatchMovementKind, BatchStatus, Fulfillment, FulfillmentLine, FulfillmentStatus, PrepBatch, Waste,
    WasteReason,
};
pub use provider::ManggagedongServiceProvider;
pub use services::kitchen::Kitchen;
pub use support::{BatchResult, FulfillOrderLine, NewBatch, NewWaste};
