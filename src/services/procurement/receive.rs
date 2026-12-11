use jambubiji_laravel::{ApplyStock, Ledger};
use laravel::db::{self, Transaction};
use laravel::model::{create, update};

use crate::error::{SirsakError, SirsakResult};
use crate::models::{PurchaseOrderLine, PurchaseOrderStatus, Receipt, ReceiptLine, ReceiptStatus};
use crate::support::{NewReceipt, ReceiptResult, cost, location, non_negative, normalize_key, normalize_outlet};

use super::{Procurement, base_quantity, item, lock_purchase_order, purchase_order};

impl Procurement {
    /// Posts a delivery against an ordered or partially received purchase order.
    ///
    /// Accepted quantities write a `receive` movement; rejected quantities never
    /// enter stock. Repeating a receipt key returns the posted receipt without
    /// moving stock again.
    pub async fn receive(&self, input: NewReceipt) -> SirsakResult<ReceiptResult> {
        let NewReceipt {
            key,
            po_id,
            outlet_key,
            received_at,
            notes,
            lines,
        } = input;
        let key = normalize_key(&key)?;
        let outlet_key = normalize_outlet(&outlet_key)?;

        if lines.is_empty() {
            return Err(SirsakError::EmptyReceipt { key });
        }

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<ReceiptResult> {
            if let Some(receipt) = Receipt::query().filter(Receipt::key.eq(key.as_str())).first().await? {
                let stored = ReceiptLine::query()
                    .filter(ReceiptLine::receipt_id.eq(receipt.id))
                    .order_by(ReceiptLine::id)
                    .get()
                    .await?;
                let order = purchase_order(receipt.po_id).await?;

                return Ok(ReceiptResult {
                    receipt,
                    lines: stored,
                    purchase_order: order,
                });
            }

            let mut order = lock_purchase_order(po_id).await?;

            if !matches!(
                order.status,
                PurchaseOrderStatus::Ordered | PurchaseOrderStatus::Partial
            ) {
                return Err(SirsakError::InvalidPurchaseOrderStatus {
                    id: order.id,
                    status: order.status.as_str().to_owned(),
                    action: "receive".to_owned(),
                }
                .into());
            }

            if Receipt::query().filter(Receipt::key.eq(key.as_str())).exists().await? {
                return Err(SirsakError::DuplicateKey { key }.into());
            }

            let receipt = create!(Receipt {
                key,
                po_id: order.id,
                outlet_key,
                received_at,
                status: ReceiptStatus::Posted,
                notes,
                ..
            })
            .await?;

            let mut written = Vec::with_capacity(lines.len());

            for input_line in &lines {
                let mut po_line = PurchaseOrderLine::query()
                    .filter(PurchaseOrderLine::id.eq(input_line.po_line_id))
                    .lock_for_update()
                    .first()
                    .await?
                    .ok_or(SirsakError::PurchaseOrderLineNotFound(input_line.po_line_id))?;

                if po_line.po_id != order.id {
                    return Err(SirsakError::LineNotInOrder {
                        line: po_line.id,
                        po: order.id,
                    }
                    .into());
                }

                let accepted = non_negative(input_line.accepted_quantity)?;
                let rejected = non_negative(input_line.rejected_quantity)?;
                let requested = accepted
                    .checked_add(rejected)
                    .ok_or(SirsakError::InvalidQuantity(input_line.accepted_quantity))?;

                if requested == 0 {
                    return Err(SirsakError::EmptyReceiptLine(po_line.id).into());
                }

                let item = item(po_line.item_id).await?;
                let ordered = base_quantity(&item, po_line.quantity, &po_line.unit)?;
                let remaining = ordered.saturating_sub(po_line.received_quantity);

                if requested > remaining {
                    return Err(SirsakError::OverReceive {
                        line: po_line.id,
                        requested,
                        remaining,
                    }
                    .into());
                }

                base_quantity(&item, input_line.quantity, &input_line.unit)?;
                let unit_cost = cost(input_line.unit_cost)?;

                let mut line = create!(ReceiptLine {
                    receipt_id: receipt.id,
                    po_line_id: po_line.id,
                    item_id: item.id,
                    quantity: input_line.quantity,
                    unit: input_line.unit.clone(),
                    accepted_quantity: accepted,
                    rejected_quantity: rejected,
                    unit_cost,
                    movement_id: None,
                    ..
                })
                .await?;

                if accepted > 0 {
                    let ledger_item = item.ledger_key.clone().ok_or(SirsakError::MissingLedgerKey(item.id))?;
                    let applied = Ledger::new()
                        .apply(
                            ApplyStock::new(ledger_item, location(&receipt.outlet_key), accepted, "receive")
                                .reference(format!("po:{}", order.key))
                                .idempotency_key(format!("sirsakratu:receipt:{}:line:{}", receipt.key, line.id)),
                        )
                        .await?;

                    update!(line {
                        movement_id: Some(applied.movement.id)
                    })
                    .await?;
                }

                update!(po_line { received_quantity += accepted }).await?;
                written.push(line);
            }

            let all = PurchaseOrderLine::query()
                .filter(PurchaseOrderLine::po_id.eq(order.id))
                .order_by(PurchaseOrderLine::id)
                .get()
                .await?;

            let mut ordered_total = 0i64;
            let mut received_total = 0i64;

            for line in &all {
                let item = item(line.item_id).await?;
                let ordered = base_quantity(&item, line.quantity, &line.unit)?;
                ordered_total = ordered_total
                    .checked_add(ordered)
                    .ok_or(SirsakError::InvalidQuantity(line.quantity))?;
                received_total = received_total
                    .checked_add(line.received_quantity)
                    .ok_or(SirsakError::InvalidQuantity(line.received_quantity))?;
            }

            let status = if received_total == 0 {
                PurchaseOrderStatus::Ordered
            } else if received_total >= ordered_total {
                PurchaseOrderStatus::Received
            } else {
                PurchaseOrderStatus::Partial
            };

            update!(order { status: status }).await?;

            Ok(ReceiptResult {
                receipt,
                lines: written,
                purchase_order: order,
            })
        })
        .await;

        crate::error::unpack(outcome)
    }
}
