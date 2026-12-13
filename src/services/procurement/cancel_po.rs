use laravel::db::{self, Transaction};
use laravel::model::update;

use crate::error::{SirsakError, SirsakResult};
use crate::models::{PurchaseOrder, PurchaseOrderStatus};

use super::{Procurement, lock_purchase_order};

impl Procurement {
    /// Cancels a draft or ordered purchase order.
    ///
    /// A purchase order that already received stock cannot be cancelled.
    /// Cancelling a cancelled order returns it unchanged.
    pub async fn cancel_po(&self, po_id: i64) -> SirsakResult<PurchaseOrder> {
        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<PurchaseOrder> {
            let mut order = lock_purchase_order(po_id).await?;

            match order.status {
                PurchaseOrderStatus::Draft | PurchaseOrderStatus::Ordered => {}
                PurchaseOrderStatus::Cancelled => return Ok(order),
                PurchaseOrderStatus::Partial | PurchaseOrderStatus::Received => {
                    return Err(SirsakError::InvalidPurchaseOrderStatus {
                        id: order.id,
                        status: order.status.as_str().to_owned(),
                        action: "cancel".to_owned(),
                    }
                    .into());
                }
            }

            update!(order {
                status: PurchaseOrderStatus::Cancelled
            })
            .await?;

            Ok(order)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
