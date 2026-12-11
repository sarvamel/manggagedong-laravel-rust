//! Kitchen batches, fulfillments, and waste for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! The package stores planned production in `mangga_batches`, the movements a
//! batch writes in `mangga_batch_movements`, order-line consumption in
//! `mangga_fulfillments` and `mangga_fulfillment_lines`, and stock loss in
//! `mangga_waste`. [`Kitchen`] explodes recipes through `pisangambon` and
//! writes stock through `jambubiji`.
//!
//! ```no_run
//! use laravel::Application;
//! use manggagedong_laravel::ManggaGedongServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(ManggaGedongServiceProvider);
//!     })
//!     .create();
//! ```

mod error;
mod models;
mod provider;
mod services;
mod support;

pub use error::{ManggaError, ManggaResult};
pub use models::{
    BatchMovement, BatchMovementKind, BatchStatus, Fulfillment, FulfillmentLine, FulfillmentStatus, PrepBatch, Waste,
    WasteReason,
};
pub use provider::ManggaGedongServiceProvider;
pub use services::kitchen::Kitchen;
pub use support::{BatchResult, FulfillOrderLine, NewBatch, NewWaste};
