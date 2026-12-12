/// One line of a new purchase order.
#[derive(Clone, Debug)]
pub struct NewPurchaseOrderLine {
    /// The nanasmadu item ID.
    pub item_id: i64,
    /// The ordered quantity in `unit`.
    pub quantity: i64,
    /// The unit the quantity is measured in.
    pub unit: String,
    /// The price per unit in minor units.
    pub unit_price: i64,
}

impl NewPurchaseOrderLine {
    /// A line for `quantity` units at `unit_price`.
    pub fn new(item_id: i64, quantity: i64, unit: impl Into<String>, unit_price: i64) -> Self {
        Self {
            item_id,
            quantity,
            unit: unit.into(),
            unit_price,
        }
    }
}
