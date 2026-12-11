use laravel::model::create;

use crate::error::{SirsakError, SirsakResult};
use crate::models::{Bill, BillStatus, PurchaseOrder};
use crate::support::{NewBill, amount, normalize_currency, normalize_key};

use super::{Procurement, purchase_order, supplier};

impl Procurement {
    /// Creates an open supplier bill.
    ///
    /// When the bill names a purchase order, the supplier and currency must
    /// match that order.
    pub async fn create_bill(&self, input: NewBill) -> SirsakResult<Bill> {
        let key = normalize_key(&input.key)?;
        let currency = normalize_currency(&input.currency)?;
        let amount = amount(input.amount)?;
        let supplier = supplier(input.supplier_contact_id).await?;

        if let Some(po_id) = input.po_id {
            let order: PurchaseOrder = purchase_order(po_id).await?;

            if order.supplier_contact_id != supplier.id {
                return Err(SirsakError::NotSupplier(supplier.id));
            }

            if order.currency != currency {
                return Err(SirsakError::InvalidCurrency {
                    currency,
                    reason: format!("purchase order {} uses {}", order.key, order.currency),
                });
            }
        }

        if Bill::query().filter(Bill::key.eq(key.as_str())).exists().await? {
            return Err(SirsakError::DuplicateKey { key });
        }

        Ok(create!(Bill {
            key,
            supplier_contact_id: supplier.id,
            po_id: input.po_id,
            amount,
            currency,
            due_at: input.due_at,
            status: BillStatus::Open,
            ..
        })
        .await?)
    }
}
