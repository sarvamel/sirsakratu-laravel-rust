/// One line of an arriving delivery.
#[derive(Clone, Debug)]
pub struct NewReceiptLine {
    /// The purchase order line.
    pub po_line_id: i64,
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
}

impl NewReceiptLine {
    /// A delivered line with accepted and rejected base quantities.
    pub fn new(
        po_line_id: i64,
        quantity: i64,
        unit: impl Into<String>,
        accepted_quantity: i64,
        rejected_quantity: i64,
        unit_cost: i64,
    ) -> Self {
        Self {
            po_line_id,
            quantity,
            unit: unit.into(),
            accepted_quantity,
            rejected_quantity,
            unit_cost,
        }
    }
}
