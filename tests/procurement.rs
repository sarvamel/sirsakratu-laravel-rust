//! Integration tests for purchase orders, receipts, bills, and payments.

mod common;

use jambubiji_laravel::Ledger;
use laravel::Application;
use laravel::time::Timestamp;
use nanasmadu_laravel::{Catalog, NewItem};
use salakbali_laravel::{ContactKind, Contacts, NewContact};
use sirsakratu_laravel::{
    BillStatus, NewBill, NewPurchaseOrder, NewPurchaseOrderLine, NewReceipt, NewReceiptLine, Procurement,
    PurchaseOrderStatus, ReceiptStatus, SirsakError,
};

const STORE: &str = "store:pusat";

fn procurement() -> Procurement {
    Procurement::new()
}

async fn supplier() -> i64 {
    Contacts::new()
        .create(NewContact::new(ContactKind::Supplier, "Kopi Nusantara"))
        .await
        .expect("supplier")
        .id
}

async fn customer() -> i64 {
    Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Budi"))
        .await
        .expect("customer")
        .id
}

async fn beans() -> i64 {
    Catalog::new()
        .create_item(NewItem::ingredient("arabica", "Arabica", "g", "stock:arabica"))
        .await
        .expect("item")
        .id
}

async fn ordered_po(key: &str, item_id: i64) -> i64 {
    let order = procurement()
        .create_po(
            NewPurchaseOrder::new(key, supplier().await, STORE, "IDR")
                .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 120_000)),
        )
        .await
        .expect("po");

    procurement().order(order.id).await.expect("order").id
}

async fn balance(item: &str) -> i64 {
    Ledger::new()
        .balance(item, STORE)
        .await
        .expect("balance")
        .map_or(0, |balance| balance.quantity)
}

fn receipt(key: &str, po_id: i64, line_id: i64, accepted: i64, rejected: i64) -> NewReceipt {
    let quantity = accepted + rejected;

    NewReceipt::new(
        key,
        po_id,
        STORE,
        vec![NewReceiptLine::new(line_id, quantity, "g", accepted, rejected, 120)],
    )
}

#[laravel::test(app = common::create)]
async fn creates_and_orders_a_purchase_order(_app: Application) -> laravel::Result<()> {
    let item_id = beans().await;
    let order = procurement()
        .create_po(
            NewPurchaseOrder::new("po-1", supplier().await, STORE, "IDR")
                .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 120_000)),
        )
        .await?;

    assert_eq!(order.status, PurchaseOrderStatus::Draft);
    assert_eq!(order.ordered_at, None);
    assert_eq!(order.currency, "IDR");

    let lines = procurement().po_lines(order.id).await?;

    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].quantity, 10);
    assert_eq!(lines[0].unit, "kg");
    assert_eq!(lines[0].line_total, 1_200_000);
    assert_eq!(lines[0].received_quantity, 0);

    let ordered = procurement().order(order.id).await?;

    assert_eq!(ordered.status, PurchaseOrderStatus::Ordered);
    assert!(ordered.ordered_at.is_some());

    let again = procurement().order(order.id).await?;
    assert_eq!(again.status, PurchaseOrderStatus::Ordered);
    assert!(again.ordered_at.is_some());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn receives_in_two_deliveries(_app: Application) -> laravel::Result<()> {
    let item_id = beans().await;
    let po_id = ordered_po("po-1", item_id).await;
    let line_id = procurement().po_lines(po_id).await?[0].id;

    let first = procurement()
        .receive(receipt("receipt-1", po_id, line_id, 4_000, 500))
        .await?;

    assert_eq!(first.receipt.status, ReceiptStatus::Posted);
    assert_eq!(first.lines.len(), 1);
    assert_eq!(first.lines[0].accepted_quantity, 4_000);
    assert_eq!(first.lines[0].rejected_quantity, 500);
    assert!(first.lines[0].movement_id.is_some());
    assert_eq!(first.purchase_order.status, PurchaseOrderStatus::Partial);
    assert_eq!(balance("stock:arabica").await, 4_000);

    let second = procurement()
        .receive(receipt("receipt-2", po_id, line_id, 6_000, 0))
        .await?;

    assert_eq!(second.purchase_order.status, PurchaseOrderStatus::Received);
    assert_eq!(balance("stock:arabica").await, 10_000);

    let lines = procurement().po_lines(po_id).await?;

    assert_eq!(lines[0].received_quantity, 10_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_over_receive(_app: Application) -> laravel::Result<()> {
    let item_id = beans().await;
    let po_id = ordered_po("po-1", item_id).await;
    let line_id = procurement().po_lines(po_id).await?[0].id;

    let error = procurement()
        .receive(receipt("receipt-1", po_id, line_id, 9_000, 2_000))
        .await
        .unwrap_err();

    assert!(matches!(error, SirsakError::OverReceive { .. }));
    assert_eq!(balance("stock:arabica").await, 0);

    let order = procurement().find_po(po_id).await?.expect("po");
    let lines = procurement().po_lines(po_id).await?;

    assert_eq!(order.status, PurchaseOrderStatus::Ordered);
    assert_eq!(lines[0].received_quantity, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_a_draft_purchase_order(_app: Application) -> laravel::Result<()> {
    let item_id = beans().await;
    let order = procurement()
        .create_po(
            NewPurchaseOrder::new("po-1", supplier().await, STORE, "IDR")
                .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 120_000)),
        )
        .await?;
    let line_id = procurement().po_lines(order.id).await?[0].id;

    let error = procurement()
        .receive(receipt("receipt-1", order.id, line_id, 10_000, 0))
        .await
        .unwrap_err();

    assert!(matches!(error, SirsakError::InvalidPurchaseOrderStatus { .. }));
    assert_eq!(balance("stock:arabica").await, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn receiving_the_same_key_is_idempotent(_app: Application) -> laravel::Result<()> {
    let item_id = beans().await;
    let po_id = ordered_po("po-1", item_id).await;
    let line_id = procurement().po_lines(po_id).await?[0].id;

    let first = procurement()
        .receive(receipt("receipt-1", po_id, line_id, 10_000, 0))
        .await?;
    let second = procurement()
        .receive(receipt("receipt-1", po_id, line_id, 10_000, 0))
        .await?;

    assert_eq!(second.receipt.id, first.receipt.id);
    assert_eq!(balance("stock:arabica").await, 10_000);
    assert_eq!(procurement().receipt_lines(first.receipt.id).await?.len(), 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejected_goods_never_enter_stock(_app: Application) -> laravel::Result<()> {
    let item_id = beans().await;
    let po_id = ordered_po("po-1", item_id).await;
    let line_id = procurement().po_lines(po_id).await?[0].id;

    let result = procurement()
        .receive(receipt("receipt-1", po_id, line_id, 0, 1_000))
        .await?;

    assert_eq!(balance("stock:arabica").await, 0);
    assert_eq!(result.lines[0].movement_id, None);
    assert_eq!(result.purchase_order.status, PurchaseOrderStatus::Ordered);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn pays_a_bill_in_two_parts(_app: Application) -> laravel::Result<()> {
    let supplier_id = supplier().await;
    let due: Timestamp = laravel::now().into();
    let bill = procurement()
        .create_bill(NewBill::new("bill-1", supplier_id, 100_000, "IDR", due))
        .await?;

    assert_eq!(bill.status, BillStatus::Open);

    let partial = procurement().pay_bill(bill.id, 40_000, Some("transfer-1")).await?;
    assert_eq!(partial.status, BillStatus::Partial);

    let paid = procurement().pay_bill(bill.id, 60_000, None).await?;
    assert_eq!(paid.status, BillStatus::Paid);
    assert_eq!(procurement().bill_payments(bill.id).await?.len(), 2);

    let error = procurement().pay_bill(bill.id, 1, None).await.unwrap_err();
    assert!(matches!(error, SirsakError::BillNotPayable { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_an_overpayment(_app: Application) -> laravel::Result<()> {
    let supplier_id = supplier().await;
    let due: Timestamp = laravel::now().into();
    let bill = procurement()
        .create_bill(NewBill::new("bill-1", supplier_id, 1_000, "IDR", due))
        .await?;

    let error = procurement().pay_bill(bill.id, 1_500, None).await.unwrap_err();

    assert!(matches!(error, SirsakError::Overpayment { .. }));

    let stored = procurement().find_bill(bill.id).await?.expect("bill");

    assert_eq!(stored.status, BillStatus::Open);
    assert!(procurement().bill_payments(bill.id).await?.is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_a_customer_as_supplier(_app: Application) -> laravel::Result<()> {
    let item_id = beans().await;
    let error = procurement()
        .create_po(
            NewPurchaseOrder::new("po-1", customer().await, STORE, "IDR")
                .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 100)),
        )
        .await
        .unwrap_err();

    assert!(matches!(error, SirsakError::NotSupplier(_)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_duplicate_keys(_app: Application) -> laravel::Result<()> {
    let item_id = beans().await;
    let supplier_id = supplier().await;
    let due: Timestamp = laravel::now().into();

    procurement()
        .create_po(
            NewPurchaseOrder::new("po-1", supplier_id, STORE, "IDR")
                .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 100)),
        )
        .await?;

    let error = procurement()
        .create_po(
            NewPurchaseOrder::new("po-1", supplier_id, STORE, "IDR")
                .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 100)),
        )
        .await
        .unwrap_err();

    assert!(matches!(error, SirsakError::DuplicateKey { .. }));

    procurement()
        .create_bill(NewBill::new("bill-1", supplier_id, 1_000, "IDR", due))
        .await?;

    let error = procurement()
        .create_bill(NewBill::new("bill-1", supplier_id, 1_000, "IDR", due))
        .await
        .unwrap_err();

    assert!(matches!(error, SirsakError::DuplicateKey { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn bill_currency_must_match_the_purchase_order(_app: Application) -> laravel::Result<()> {
    let item_id = beans().await;
    let supplier_id = supplier().await;
    let order = procurement()
        .create_po(
            NewPurchaseOrder::new("po-1", supplier_id, STORE, "IDR")
                .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 100)),
        )
        .await?;
    let due: Timestamp = laravel::now().into();

    let error = procurement()
        .create_bill(NewBill::new("bill-1", supplier_id, 1_000, "USD", due).po(order.id))
        .await
        .unwrap_err();

    assert!(matches!(error, SirsakError::InvalidCurrency { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn cancels_a_draft_purchase_order(_app: Application) -> laravel::Result<()> {
    let item_id = beans().await;
    let order = procurement()
        .create_po(
            NewPurchaseOrder::new("po-1", supplier().await, STORE, "IDR")
                .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 120_000)),
        )
        .await?;

    let cancelled = procurement().cancel_po(order.id).await?;

    assert_eq!(cancelled.status, PurchaseOrderStatus::Cancelled);
    assert!(cancelled.ordered_at.is_none());

    let again = procurement().cancel_po(order.id).await?;
    assert_eq!(again.status, PurchaseOrderStatus::Cancelled);

    let line_id = procurement().po_lines(order.id).await?[0].id;
    let error = procurement()
        .receive(receipt("receipt-1", order.id, line_id, 1_000, 0))
        .await
        .unwrap_err();

    assert!(matches!(error, SirsakError::InvalidPurchaseOrderStatus { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn cancels_an_ordered_purchase_order(_app: Application) -> laravel::Result<()> {
    let po_id = ordered_po("po-1", beans().await).await;

    let cancelled = procurement().cancel_po(po_id).await?;

    assert_eq!(cancelled.status, PurchaseOrderStatus::Cancelled);
    assert!(cancelled.ordered_at.is_some());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn refuses_to_cancel_after_a_delivery(_app: Application) -> laravel::Result<()> {
    let item_id = beans().await;
    let po_id = ordered_po("po-1", item_id).await;
    let line_id = procurement().po_lines(po_id).await?[0].id;

    procurement()
        .receive(receipt("receipt-1", po_id, line_id, 4_000, 0))
        .await?;

    let error = procurement().cancel_po(po_id).await.unwrap_err();

    assert!(matches!(error, SirsakError::InvalidPurchaseOrderStatus { .. }));

    let stored = procurement().find_po(po_id).await?.expect("po");

    assert_eq!(stored.status, PurchaseOrderStatus::Partial);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn voids_an_open_bill(_app: Application) -> laravel::Result<()> {
    let due: Timestamp = laravel::now().into();
    let bill = procurement()
        .create_bill(NewBill::new("bill-1", supplier().await, 1_000, "IDR", due))
        .await?;

    let voided = procurement().void_bill(bill.id).await?;

    assert_eq!(voided.status, BillStatus::Void);

    let again = procurement().void_bill(bill.id).await?;
    assert_eq!(again.status, BillStatus::Void);

    let error = procurement().pay_bill(bill.id, 1, None).await.unwrap_err();

    assert!(matches!(error, SirsakError::BillNotPayable { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn refuses_to_void_a_bill_with_a_payment(_app: Application) -> laravel::Result<()> {
    let due: Timestamp = laravel::now().into();
    let bill = procurement()
        .create_bill(NewBill::new("bill-1", supplier().await, 10_000, "IDR", due))
        .await?;

    procurement().pay_bill(bill.id, 4_000, Some("transfer-1")).await?;

    let error = procurement().void_bill(bill.id).await.unwrap_err();

    assert!(matches!(error, SirsakError::BillNotVoidable { .. }));

    let stored = procurement().find_bill(bill.id).await?.expect("bill");

    assert_eq!(stored.status, BillStatus::Partial);

    Ok(())
}
