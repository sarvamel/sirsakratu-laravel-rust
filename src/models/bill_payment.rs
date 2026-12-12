use laravel::model::model;
use laravel::time::Timestamp;

/// One payment against a bill.
#[model(table = "sirsakratu_bill_payments")]
pub struct BillPayment {
    /// The primary key.
    pub id: i64,
    /// The bill.
    pub bill_id: i64,
    /// The paid amount in minor units.
    pub amount: i64,
    /// When the payment was made.
    pub paid_at: Timestamp,
    /// An external reference.
    pub reference: Option<String>,
}
