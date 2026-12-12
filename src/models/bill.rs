use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// How much of a bill is paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BillStatus {
    /// Nothing is paid.
    Open,
    /// Some is paid.
    Partial,
    /// Everything is paid.
    Paid,
    /// The bill is cancelled.
    Void,
}

impl BillStatus {
    /// The name stored in the `status` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Partial => "partial",
            Self::Paid => "paid",
            Self::Void => "void",
        }
    }
}

/// A supplier invoice.
#[model(table = "sirsakratu_bills")]
pub struct Bill {
    /// The primary key.
    pub id: i64,
    /// The stable bill key.
    pub key: String,
    /// The supplier contact.
    pub supplier_contact_id: i64,
    /// The purchase order the bill settles.
    pub po_id: Option<i64>,
    /// The bill total in minor units.
    pub amount: i64,
    /// The three-letter currency code.
    pub currency: String,
    /// When the bill is due.
    pub due_at: Timestamp,
    /// The current state.
    #[default]
    pub status: BillStatus,
    /// When the bill was created.
    pub created_at: Timestamp,
    /// When the bill was last updated.
    pub updated_at: Timestamp,
}
