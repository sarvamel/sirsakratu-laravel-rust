use laravel::db::{self, Transaction};
use laravel::model::update;

use crate::error::{SirsakError, SirsakResult};
use crate::models::{Bill, BillPayment, BillStatus};

use super::{Procurement, lock_bill};

impl Procurement {
    /// Voids an open bill that has no payments.
    ///
    /// A bill with a payment cannot be voided because this package does not
    /// reverse payments. Voiding a voided bill returns it unchanged.
    pub async fn void_bill(&self, bill_id: i64) -> SirsakResult<Bill> {
        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<Bill> {
            let mut bill = lock_bill(bill_id).await?;

            if bill.status == BillStatus::Void {
                return Ok(bill);
            }

            if bill.status != BillStatus::Open {
                return Err(SirsakError::BillNotVoidable {
                    id: bill.id,
                    status: bill.status.as_str().to_owned(),
                }
                .into());
            }

            let paid = BillPayment::query()
                .filter(BillPayment::bill_id.eq(bill.id))
                .exists()
                .await?;

            if paid {
                return Err(SirsakError::BillNotVoidable {
                    id: bill.id,
                    status: bill.status.as_str().to_owned(),
                }
                .into());
            }

            update!(bill {
                status: BillStatus::Void
            })
            .await?;

            Ok(bill)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
