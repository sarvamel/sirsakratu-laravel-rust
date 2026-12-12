use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Where a purchase order is in its lifecycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PurchaseOrderStatus {
    /// Created but not sent to the supplier.
    Draft,
    /// Sent to the supplier.
    Ordered,
    /// Some lines arrived.
    Partial,
    /// Every line arrived.
    Received,
    /// Cancelled before completion.
    Cancelled,
}

impl PurchaseOrderStatus {
    /// The name stored in the `status` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Ordered => "ordered",
            Self::Partial => "partial",
            Self::Received => "received",
            Self::Cancelled => "cancelled",
        }
    }
}

/// An order sent to a supplier.
#[model(table = "sirsakratu_purchase_orders")]
pub struct PurchaseOrder {
    /// The primary key.
    pub id: i64,
    /// The stable purchase order key.
    pub key: String,
    /// The supplier contact.
    pub supplier_contact_id: i64,
    /// The outlet or store that receives the goods.
    pub outlet_key: String,
    /// The current state.
    #[default]
    pub status: PurchaseOrderStatus,
    /// The three-letter currency code.
    pub currency: String,
    /// When the order was sent.
    pub ordered_at: Option<Timestamp>,
    /// When delivery is expected.
    pub expected_at: Option<Timestamp>,
    /// Free-form notes.
    pub notes: Option<String>,
    /// When the order was created.
    pub created_at: Timestamp,
    /// When the order was last updated.
    pub updated_at: Timestamp,
}
