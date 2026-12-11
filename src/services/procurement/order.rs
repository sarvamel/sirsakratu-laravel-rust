use laravel::db::{self, Transaction};
use laravel::model::update;
use laravel::time::Timestamp;

use crate::error::{SirsakError, SirsakResult};
use crate::models::{PurchaseOrder, PurchaseOrderStatus};

use super::{Procurement, lock_purchase_order};

impl Procurement {
    /// Marks a draft purchase order as ordered.
    ///
    /// Ordering an already ordered order returns it unchanged.
    pub async fn order(&self, po_id: i64) -> SirsakResult<PurchaseOrder> {
        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<PurchaseOrder> {
            let mut order = lock_purchase_order(po_id).await?;

            match order.status {
                PurchaseOrderStatus::Ordered => return Ok(order),
                PurchaseOrderStatus::Draft => {}
                PurchaseOrderStatus::Partial | PurchaseOrderStatus::Received | PurchaseOrderStatus::Cancelled => {
                    return Err(SirsakError::InvalidPurchaseOrderStatus {
                        id: order.id,
                        status: order.status.as_str().to_owned(),
                        action: "order".to_owned(),
                    }
                    .into());
                }
            }

            let now: Timestamp = laravel::now().into();

            update!(order {
                status: PurchaseOrderStatus::Ordered,
                ordered_at: Some(now)
            })
            .await?;

            Ok(order)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
