use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Whether a receipt has changed stock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReceiptStatus {
    /// Recorded but not posted.
    Draft,
    /// Posted and its movements are written.
    Posted,
}

impl ReceiptStatus {
    /// The name stored in the `status` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Posted => "posted",
        }
    }
}

/// Goods that arrived against a purchase order.
#[model(table = "sirsakratu_receipts")]
pub struct Receipt {
    /// The primary key.
    pub id: i64,
    /// The stable receipt key.
    pub key: String,
    /// The purchase order.
    pub po_id: i64,
    /// The outlet or store that received the goods.
    pub outlet_key: String,
    /// When the goods arrived.
    pub received_at: Timestamp,
    /// The current state.
    #[default]
    pub status: ReceiptStatus,
    /// Free-form notes.
    pub notes: Option<String>,
    /// When the receipt was created.
    pub created_at: Timestamp,
    /// When the receipt was last updated.
    pub updated_at: Timestamp,
}
