use laravel::model::model;
use laravel::time::Timestamp;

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
