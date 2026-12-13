//! Purchase orders, receipts, bills, and payments.

mod cancel_po;
mod create_bill;
mod create_po;
mod find;
mod order;
mod pay_bill;
mod receive;
mod void_bill;

use nanasmadu_laravel::{Catalog, Item, ItemId};
use salakbali_laravel::{Contact, ContactId, ContactKind, Contacts};
use sawomatang_laravel::{Quantity, Rounding, UnitCode, UnitRegistry};

use crate::error::{SirsakError, SirsakResult};
use crate::models::{Bill, PurchaseOrder};

/// Creates purchase orders, receives deliveries, and pays supplier bills.
#[derive(Clone, Copy, Debug, Default)]
pub struct Procurement;

impl Procurement {
    /// A procurement service with no state.
    pub fn new() -> Self {
        Self
    }
}

pub(crate) async fn item(item_id: i64) -> SirsakResult<Item> {
    Catalog::new()
        .find_item_by_id(ItemId::new(item_id))
        .await
        .map_err(|error| SirsakError::Database(error.into()))?
        .ok_or(SirsakError::ItemNotFound(item_id))
}

pub(crate) async fn supplier(contact_id: i64) -> SirsakResult<Contact> {
    let contact = Contacts::new()
        .find_by_id(ContactId::new(contact_id))
        .await
        .map_err(|error| SirsakError::Database(error.into()))?
        .ok_or(SirsakError::ContactNotFound(contact_id))?;

    if contact.kind != ContactKind::Supplier {
        return Err(SirsakError::NotSupplier(contact.id));
    }

    Ok(contact)
}

pub(crate) async fn purchase_order(po_id: i64) -> SirsakResult<PurchaseOrder> {
    PurchaseOrder::query()
        .filter(PurchaseOrder::id.eq(po_id))
        .first()
        .await?
        .ok_or(SirsakError::PurchaseOrderNotFound(po_id))
}

pub(crate) async fn lock_purchase_order(po_id: i64) -> SirsakResult<PurchaseOrder> {
    PurchaseOrder::query()
        .filter(PurchaseOrder::id.eq(po_id))
        .lock_for_update()
        .first()
        .await?
        .ok_or(SirsakError::PurchaseOrderNotFound(po_id))
}

pub(crate) async fn lock_bill(bill_id: i64) -> SirsakResult<Bill> {
    Bill::query()
        .filter(Bill::id.eq(bill_id))
        .lock_for_update()
        .first()
        .await?
        .ok_or(SirsakError::BillNotFound(bill_id))
}

/// Converts a quantity in `unit` to the item's base unit.
pub(crate) fn base_quantity(item: &Item, quantity: i64, unit: &str) -> SirsakResult<i64> {
    let source = UnitCode::new(unit)?;
    let target = UnitCode::new(item.base_unit.as_str())?;
    let registry = UnitRegistry::standard();
    let converted = Quantity::new(quantity, source).convert_to(&registry, &target, Rounding::HalfUp)?;

    Ok(converted.amount())
}
