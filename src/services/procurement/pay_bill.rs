use laravel::db::{self, Transaction};
use laravel::model::create;
use laravel::model::update;
use laravel::time::Timestamp;

use crate::error::{SirsakError, SirsakResult};
use crate::models::{Bill, BillPayment, BillStatus};
use crate::support::{amount as checked_amount, normalize_reference};

use super::{Procurement, lock_bill};

impl Procurement {
    /// Pays part or all of an open bill.
    ///
    /// The payment may not exceed what is still owed. The bill becomes `paid`
    /// when the payments cover the total and `partial` otherwise.
    pub async fn pay_bill(&self, bill_id: i64, amount: i64, reference: Option<&str>) -> SirsakResult<Bill> {
        let amount = checked_amount(amount)?;
        let reference = normalize_reference(reference)?;

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<Bill> {
            let mut bill = lock_bill(bill_id).await?;

            if !matches!(bill.status, BillStatus::Open | BillStatus::Partial) {
                return Err(SirsakError::BillNotPayable {
                    id: bill.id,
                    status: bill.status.as_str().to_owned(),
                }
                .into());
            }

            let payments = BillPayment::query()
                .filter(BillPayment::bill_id.eq(bill.id))
                .get()
                .await?;

            let mut paid = 0i64;

            for payment in &payments {
                paid = paid
                    .checked_add(payment.amount)
                    .ok_or(SirsakError::InvalidAmount(payment.amount))?;
            }

            let remaining = bill
                .amount
                .checked_sub(paid)
                .ok_or(SirsakError::InvalidAmount(bill.amount))?;

            if amount > remaining {
                return Err(SirsakError::Overpayment { amount, remaining }.into());
            }

            let now: Timestamp = laravel::now().into();

            create!(BillPayment {
                bill_id: bill.id,
                amount,
                paid_at: now,
                reference,
            })
            .await?;

            let status = if amount == remaining {
                BillStatus::Paid
            } else {
                BillStatus::Partial
            };

            update!(bill { status: status }).await?;

            Ok(bill)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
