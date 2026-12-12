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

/// One item ordered from a supplier.
#[model(table = "sirsakratu_po_lines")]
pub struct PurchaseOrderLine {
    /// The primary key.
    pub id: i64,
    /// The purchase order.
    pub po_id: i64,
    /// The nanasmadu item ID.
    pub item_id: i64,
    /// The ordered quantity in `unit`.
    pub quantity: i64,
    /// The unit the quantity is measured in.
    pub unit: String,
    /// The price per unit in minor units.
    pub unit_price: i64,
    /// The line total in minor units.
    pub line_total: i64,
    /// How much has arrived, in the item's base unit.
    #[default]
    pub received_quantity: i64,
    /// When the line was created.
    pub created_at: Timestamp,
    /// When the line was last updated.
    pub updated_at: Timestamp,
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

/// One line of an arriving delivery.
#[model(table = "sirsakratu_receipt_lines")]
pub struct ReceiptLine {
    /// The primary key.
    pub id: i64,
    /// The receipt.
    pub receipt_id: i64,
    /// The purchase order line.
    pub po_line_id: i64,
    /// The nanasmadu item ID.
    pub item_id: i64,
    /// The delivered quantity in `unit`.
    pub quantity: i64,
    /// The unit the delivered quantity is measured in.
    pub unit: String,
    /// The accepted quantity in the item's base unit.
    pub accepted_quantity: i64,
    /// The rejected quantity in the item's base unit.
    pub rejected_quantity: i64,
    /// The cost per base unit in minor units.
    pub unit_cost: i64,
    /// The jambubiji movement ID, when stock moved.
    pub movement_id: Option<i64>,
    /// When the line was created.
    pub created_at: Timestamp,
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

/// One payment against a bill.
#[model(table = "sirsakratu_bill_payments")]
pub struct BillPayment {
    /// The primary key.
    pub id: i64,
    /// The bill.
    pub bill_id: i64,
    /// The paid amount in minor units.
    pub amount: i64,
    /// When the payment was made.
    pub paid_at: Timestamp,
    /// An external reference.
    pub reference: Option<String>,
}
