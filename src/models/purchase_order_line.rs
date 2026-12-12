use laravel::model::model;
use laravel::time::Timestamp;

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
