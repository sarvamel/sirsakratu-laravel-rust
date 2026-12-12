use laravel::time::Timestamp;

use crate::support::NewPurchaseOrderLine;

/// The values needed to create a purchase order.
#[derive(Clone, Debug)]
pub struct NewPurchaseOrder {
    /// The stable purchase order key.
    pub key: String,
    /// The supplier contact.
    pub supplier_contact_id: i64,
    /// The outlet or store that receives the goods.
    pub outlet_key: String,
    /// The three-letter currency code.
    pub currency: String,
    /// When delivery is expected.
    pub expected_at: Option<Timestamp>,
    /// Free-form notes.
    pub notes: Option<String>,
    /// The ordered lines.
    pub lines: Vec<NewPurchaseOrderLine>,
}

impl NewPurchaseOrder {
    /// A purchase order with no lines.
    pub fn new(
        key: impl Into<String>,
        supplier_contact_id: i64,
        outlet_key: impl Into<String>,
        currency: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            supplier_contact_id,
            outlet_key: outlet_key.into(),
            currency: currency.into(),
            expected_at: None,
            notes: None,
            lines: Vec::new(),
        }
    }

    /// Add an ordered line.
    pub fn line(mut self, line: NewPurchaseOrderLine) -> Self {
        self.lines.push(line);
        self
    }

    /// Set the expected delivery time.
    pub fn expected_at(mut self, at: Timestamp) -> Self {
        self.expected_at = Some(at);
        self
    }

    /// Attach notes.
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}
