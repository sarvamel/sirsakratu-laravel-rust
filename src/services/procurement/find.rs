use crate::error::SirsakResult;
use crate::models::{Bill, BillPayment, PurchaseOrder, PurchaseOrderLine, Receipt, ReceiptLine};

use super::Procurement;

impl Procurement {
    /// Finds a purchase order by ID.
    pub async fn find_po(&self, po_id: i64) -> SirsakResult<Option<PurchaseOrder>> {
        Ok(PurchaseOrder::query()
            .filter(PurchaseOrder::id.eq(po_id))
            .first()
            .await?)
    }

    /// Lists the lines of a purchase order in write order.
    pub async fn po_lines(&self, po_id: i64) -> SirsakResult<Vec<PurchaseOrderLine>> {
        Ok(PurchaseOrderLine::query()
            .filter(PurchaseOrderLine::po_id.eq(po_id))
            .order_by(PurchaseOrderLine::id)
            .get()
            .await?)
    }

    /// Finds a receipt by ID.
    pub async fn find_receipt(&self, receipt_id: i64) -> SirsakResult<Option<Receipt>> {
        Ok(Receipt::query().filter(Receipt::id.eq(receipt_id)).first().await?)
    }

    /// Lists the lines of a receipt in write order.
    pub async fn receipt_lines(&self, receipt_id: i64) -> SirsakResult<Vec<ReceiptLine>> {
        Ok(ReceiptLine::query()
            .filter(ReceiptLine::receipt_id.eq(receipt_id))
            .order_by(ReceiptLine::id)
            .get()
            .await?)
    }

    /// Finds a bill by ID.
    pub async fn find_bill(&self, bill_id: i64) -> SirsakResult<Option<Bill>> {
        Ok(Bill::query().filter(Bill::id.eq(bill_id)).first().await?)
    }

    /// Lists the payments of a bill in write order.
    pub async fn bill_payments(&self, bill_id: i64) -> SirsakResult<Vec<BillPayment>> {
        Ok(BillPayment::query()
            .filter(BillPayment::bill_id.eq(bill_id))
            .order_by(BillPayment::id)
            .get()
            .await?)
    }
}
