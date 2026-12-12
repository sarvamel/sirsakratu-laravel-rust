use laravel::time::Timestamp;

/// The values needed to create a supplier bill.
#[derive(Clone, Debug)]
pub struct NewBill {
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
}

impl NewBill {
    /// An open bill for `amount`.
    pub fn new(
        key: impl Into<String>,
        supplier_contact_id: i64,
        amount: i64,
        currency: impl Into<String>,
        due_at: Timestamp,
    ) -> Self {
        Self {
            key: key.into(),
            supplier_contact_id,
            po_id: None,
            amount,
            currency: currency.into(),
            due_at,
        }
    }

    /// Attach the purchase order the bill settles.
    pub fn po(mut self, po_id: i64) -> Self {
        self.po_id = Some(po_id);
        self
    }
}
