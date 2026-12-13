/// A `Result` whose error is [`SirsakError`].
pub type SirsakResult<T> = Result<T, SirsakError>;

/// Why a procurement operation did not succeed.
#[derive(Clone, Debug, thiserror::Error)]
pub enum SirsakError {
    /// A key was empty, longer than 150 bytes, or contained whitespace.
    #[error("invalid key `{key}`")]
    InvalidKey {
        /// The rejected key.
        key: String,
    },
    /// A quantity was zero or negative.
    #[error("invalid quantity {0}")]
    InvalidQuantity(i64),
    /// An amount was negative or outside its allowed range.
    #[error("invalid amount {0}")]
    InvalidAmount(i64),
    /// A quantity would overflow when multiplied.
    #[error("quantity overflow for {quantity} at {unit_price}")]
    Overflow {
        /// The line quantity.
        quantity: i64,
        /// The unit price.
        unit_price: i64,
    },
    /// The currency code was not three ASCII uppercase letters.
    #[error("invalid currency `{currency}`: {reason}")]
    InvalidCurrency {
        /// The rejected code.
        currency: String,
        /// Why the currency package rejected it.
        reason: String,
    },
    /// The key already belongs to another row.
    #[error("key `{key}` already exists")]
    DuplicateKey {
        /// The duplicate key.
        key: String,
    },
    /// No contact has this ID.
    #[error("contact {0} does not exist")]
    ContactNotFound(i64),
    /// The contact is not a supplier.
    #[error("contact {0} is not a supplier")]
    NotSupplier(i64),
    /// No item has this ID.
    #[error("item {0} does not exist")]
    ItemNotFound(i64),
    /// An item that must move stock has no ledger key.
    #[error("item {0} has no ledger key")]
    MissingLedgerKey(i64),
    /// A purchase order has no lines.
    #[error("purchase order `{key}` has no lines")]
    EmptyPurchaseOrder {
        /// The rejected key.
        key: String,
    },
    /// No purchase order has this ID.
    #[error("purchase order {0} does not exist")]
    PurchaseOrderNotFound(i64),
    /// The purchase order is not in a state that allows the action.
    #[error("purchase order {id} is {status} and cannot {action}")]
    InvalidPurchaseOrderStatus {
        /// The purchase order ID.
        id: i64,
        /// The current status.
        status: String,
        /// The rejected action.
        action: String,
    },
    /// No purchase order line has this ID.
    #[error("purchase order line {0} does not exist")]
    PurchaseOrderLineNotFound(i64),
    /// The line belongs to another purchase order.
    #[error("purchase order line {line} does not belong to purchase order {po}")]
    LineNotInOrder {
        /// The line ID.
        line: i64,
        /// The purchase order ID.
        po: i64,
    },
    /// A receipt would take more than the purchase order line has left.
    #[error("line {line} cannot receive {requested} more; {remaining} remains")]
    OverReceive {
        /// The purchase order line ID.
        line: i64,
        /// The accepted plus rejected quantity.
        requested: i64,
        /// The remaining quantity in base units.
        remaining: i64,
    },
    /// A receipt has no lines.
    #[error("receipt `{key}` has no lines")]
    EmptyReceipt {
        /// The rejected key.
        key: String,
    },
    /// A receipt line accepted and rejected nothing.
    #[error("receipt line for purchase order line {0} has no quantity")]
    EmptyReceiptLine(i64),
    /// No bill has this ID.
    #[error("bill {0} does not exist")]
    BillNotFound(i64),
    /// The bill is not open or partially paid.
    #[error("bill {id} is {status} and cannot be paid")]
    BillNotPayable {
        /// The bill ID.
        id: i64,
        /// The current status.
        status: String,
    },
    /// The bill is not open, so it cannot be voided.
    #[error("bill {id} is {status} and cannot be voided")]
    BillNotVoidable {
        /// The bill ID.
        id: i64,
        /// The current status.
        status: String,
    },
    /// A payment exceeds the bill's remaining amount.
    #[error("payment {amount} exceeds the remaining {remaining}")]
    Overpayment {
        /// The rejected payment.
        amount: i64,
        /// The amount still owed.
        remaining: i64,
    },
    /// The unit package failed.
    #[error("the unit conversion failed: {0}")]
    Unit(#[from] sawomatang_laravel::SawoError),
    /// The ledger package failed.
    #[error("the ledger failed: {0}")]
    Ledger(#[from] jambubiji_laravel::LedgerError),
    /// The framework failed.
    #[error("the procurement store failed: {0}")]
    Database(laravel::Error),
}

impl From<laravel::Error> for SirsakError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}

pub(crate) fn unpack<T>(outcome: laravel::Result<T>) -> SirsakResult<T> {
    outcome.map_err(|error| {
        if let Some(error) = error.downcast_ref::<SirsakError>() {
            return error.clone();
        }
        if let Some(error) = error.downcast_ref::<jambubiji_laravel::LedgerError>() {
            return SirsakError::Ledger(error.clone());
        }
        if let Some(error) = error.downcast_ref::<sawomatang_laravel::SawoError>() {
            return SirsakError::Unit(error.clone());
        }
        SirsakError::Database(error)
    })
}
