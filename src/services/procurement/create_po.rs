use laravel::db::{self, Transaction};
use laravel::model::create;

use crate::error::{SirsakError, SirsakResult};
use crate::models::{PurchaseOrder, PurchaseOrderLine, PurchaseOrderStatus};
use crate::support::{NewPurchaseOrder, cost, normalize_currency, normalize_key, normalize_outlet, positive};

use super::{Procurement, base_quantity, item, supplier};

impl Procurement {
    /// Creates a draft purchase order with its lines.
    pub async fn create_po(&self, input: NewPurchaseOrder) -> SirsakResult<PurchaseOrder> {
        let key = normalize_key(&input.key)?;
        let outlet_key = normalize_outlet(&input.outlet_key)?;
        let currency = normalize_currency(&input.currency)?;
        let supplier = supplier(input.supplier_contact_id).await?;

        if input.lines.is_empty() {
            return Err(SirsakError::EmptyPurchaseOrder { key });
        }

        if PurchaseOrder::query()
            .filter(PurchaseOrder::key.eq(key.as_str()))
            .exists()
            .await?
        {
            return Err(SirsakError::DuplicateKey { key });
        }

        let mut lines = Vec::with_capacity(input.lines.len());

        for line in &input.lines {
            let item = item(line.item_id).await?;
            let quantity = positive(line.quantity)?;
            let unit_price = cost(line.unit_price)?;

            base_quantity(&item, quantity, &line.unit)?;

            let line_total = quantity
                .checked_mul(unit_price)
                .ok_or(SirsakError::Overflow { quantity, unit_price })?;

            lines.push((item.id, quantity, line.unit.clone(), unit_price, line_total));
        }

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<PurchaseOrder> {
            let order = create!(PurchaseOrder {
                key,
                supplier_contact_id: supplier.id,
                outlet_key,
                status: PurchaseOrderStatus::Draft,
                currency,
                ordered_at: None,
                expected_at: input.expected_at,
                notes: input.notes,
                ..
            })
            .await?;

            for (item_id, quantity, unit, unit_price, line_total) in lines {
                create!(PurchaseOrderLine {
                    po_id: order.id,
                    item_id,
                    quantity,
                    unit,
                    unit_price,
                    line_total,
                    received_quantity: 0,
                    ..
                })
                .await?;
            }

            Ok(order)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
