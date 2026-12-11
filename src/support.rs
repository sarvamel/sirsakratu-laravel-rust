use dukupalembang_laravel::Currency;
use laravel::time::Timestamp;

use crate::error::{SirsakError, SirsakResult};
use crate::models::{PurchaseOrder, Receipt, ReceiptLine};

const MAX_KEY_BYTES: usize = 150;
const MAX_OUTLET_BYTES: usize = 191;
const MAX_REFERENCE_BYTES: usize = 255;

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

/// The values needed to record a delivery.
#[derive(Clone, Debug)]
pub struct NewReceipt {
    /// The stable receipt key.
    pub key: String,
    /// The purchase order.
    pub po_id: i64,
    /// The outlet or store that received the goods.
    pub outlet_key: String,
    /// When the goods arrived.
    pub received_at: Timestamp,
    /// Free-form notes.
    pub notes: Option<String>,
    /// The delivered lines.
    pub lines: Vec<NewReceiptLine>,
}

impl NewReceipt {
    /// A delivery received now with no lines.
    pub fn new(key: impl Into<String>, po_id: i64, outlet_key: impl Into<String>, lines: Vec<NewReceiptLine>) -> Self {
        let now: Timestamp = laravel::now().into();

        Self {
            key: key.into(),
            po_id,
            outlet_key: outlet_key.into(),
            received_at: now,
            notes: None,
            lines,
        }
    }

    /// Attach notes.
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}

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

/// The receipt, its lines, and the purchase order after receiving.
#[derive(Clone, Debug)]
pub struct ReceiptResult {
    /// The posted receipt.
    pub receipt: Receipt,
    /// The lines written by the receipt.
    pub lines: Vec<ReceiptLine>,
    /// The purchase order after its status and received quantities changed.
    pub purchase_order: PurchaseOrder,
}

/// The ledger location for a receiving outlet or store.
///
/// A key that already starts with `store:` or `outlet:` is used as-is; any
/// other key is treated as an outlet.
pub(crate) fn location(outlet_key: &str) -> String {
    if outlet_key.starts_with("store:") || outlet_key.starts_with("outlet:") {
        outlet_key.to_owned()
    } else {
        format!("outlet:{outlet_key}")
    }
}

pub(crate) fn normalize_key(value: &str) -> SirsakResult<String> {
    let key = value.trim();

    if key.is_empty() || key.len() > MAX_KEY_BYTES || key.chars().any(char::is_whitespace) {
        return Err(SirsakError::InvalidKey { key: value.to_owned() });
    }

    Ok(key.to_owned())
}

pub(crate) fn normalize_outlet(value: &str) -> SirsakResult<String> {
    let key = value.trim();

    if key.is_empty() || key.len() > MAX_OUTLET_BYTES || key.chars().any(char::is_whitespace) {
        return Err(SirsakError::InvalidKey { key: value.to_owned() });
    }

    Ok(key.to_owned())
}

pub(crate) fn normalize_currency(value: &str) -> SirsakResult<String> {
    let currency = Currency::new(value.trim(), 0).map_err(|error| SirsakError::InvalidCurrency {
        currency: value.to_owned(),
        reason: error.to_string(),
    })?;

    Ok(currency.code().to_owned())
}

pub(crate) fn normalize_reference(value: Option<&str>) -> SirsakResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let reference = value.trim();

    if reference.is_empty() {
        return Ok(None);
    }

    if reference.len() > MAX_REFERENCE_BYTES {
        return Err(SirsakError::InvalidKey {
            key: reference.to_owned(),
        });
    }

    Ok(Some(reference.to_owned()))
}

pub(crate) fn positive(quantity: i64) -> SirsakResult<i64> {
    if quantity <= 0 {
        return Err(SirsakError::InvalidQuantity(quantity));
    }

    Ok(quantity)
}

pub(crate) fn non_negative(quantity: i64) -> SirsakResult<i64> {
    if quantity < 0 {
        return Err(SirsakError::InvalidQuantity(quantity));
    }

    Ok(quantity)
}

pub(crate) fn amount(value: i64) -> SirsakResult<i64> {
    if value <= 0 {
        return Err(SirsakError::InvalidAmount(value));
    }

    Ok(value)
}

pub(crate) fn cost(value: i64) -> SirsakResult<i64> {
    if value < 0 {
        return Err(SirsakError::InvalidAmount(value));
    }

    Ok(value)
}
