//! Purchase orders, receipts, bills, and payments for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! [`SirsakRatuServiceProvider`] registers the package's migrations. Register it in
//! your application:
//!
//! ```no_run
//! use laravel::Application;
//! use sirsakratu_laravel::SirsakRatuServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(SirsakRatuServiceProvider);
//!     })
//!     .create();
//! ```

mod provider;

pub use provider::SirsakRatuServiceProvider;
