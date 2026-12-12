use crate::models::{PurchaseOrder, Receipt, ReceiptLine};

/// The receipt, its lines, and the purchase order after receiving.
#[derive(Clone, Debug)]
pub struct ReceiptResult {
    /// The posted receipt.
    pub receipt: Receipt,
    /// The lines written by the receipt.
    pub lines: Vec<ReceiptLine>,
    /// The purchase order after its status and received quantities changed.
    pub purchase_order: PurchaseOrder,
}
