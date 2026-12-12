//! Purchase orders, receipts, bills, and payments for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! Purchase orders live in `sirsakratu_purchase_orders` and `sirsakratu_po_lines`,
//! deliveries in `sirsakratu_receipts` and `sirsakratu_receipt_lines`, and supplier
//! invoices in `sirsakratu_bills` and `sirsakratu_bill_payments`. [`Procurement`]
//! converts quantities through `sawomatang` and writes received stock through
//! `jambubiji`.
//!
//! ```no_run
//! use laravel::Application;
//! use sirsakratu_laravel::SirsakratuServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(SirsakratuServiceProvider);
//!     })
//!     .create();
//! ```

mod error;
mod models;
mod provider;
mod services;
mod support;

pub use error::{SirsakError, SirsakResult};
pub use models::{
    Bill, BillPayment, BillStatus, PurchaseOrder, PurchaseOrderLine, PurchaseOrderStatus, Receipt, ReceiptLine,
    ReceiptStatus,
};
pub use provider::SirsakratuServiceProvider;
pub use services::procurement::Procurement;
pub use support::{NewBill, NewPurchaseOrder, NewPurchaseOrderLine, NewReceipt, NewReceiptLine, ReceiptResult};
