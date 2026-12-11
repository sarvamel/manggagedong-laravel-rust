//! Kitchen prep batches, fulfillments, and waste for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! [`ManggaGedongServiceProvider`] registers the package's migrations. Register it in
//! your application:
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

mod provider;

pub use provider::ManggaGedongServiceProvider;
