# Usage

This page walks through every operation in `sirsakratu-laravel` `0.1.8`, then assembles them into
one purchase from ordering to payment. Each snippet is an independent example that assumes a
freshly ordered purchase order and a fresh receipt key unless it says otherwise; the complete
purchase at the end runs the calls in one sequence.

## Create a purchase order

`create_po` validates the key, outlet, currency, supplier, and lines, then inserts a draft order
and its lines in one transaction
([`src/services/procurement/create_po.rs:10-79`](../src/services/procurement/create_po.rs#L10-L79)).

```rust
use sirsakratu_laravel::{NewPurchaseOrder, NewPurchaseOrderLine, Procurement};

let procurement = Procurement::new();

let order = procurement
    .create_po(
        NewPurchaseOrder::new("po-2026-001", supplier_id, "store:pusat", "IDR")
            .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 120_000))
            .expected_at(delivery_date)
            .notes("deliver before noon"),
    )
    .await?;

assert_eq!(order.status, sirsakratu_laravel::PurchaseOrderStatus::Draft);
assert_eq!(order.currency, "IDR");
```

| Input | Rule | Error when broken |
| --- | --- | --- |
| `key` | Trimmed, 1 to 150 bytes, no whitespace | `InvalidKey` |
| `outlet_key` | Trimmed, 1 to 191 bytes, no whitespace | `InvalidKey` |
| `currency` | Three ASCII uppercase letters | `InvalidCurrency` |
| `supplier_contact_id` | The contact exists and is a supplier | `ContactNotFound`, `NotSupplier` |
| `lines` | At least one line | `EmptyPurchaseOrder` |
| Line `item_id` | The item exists | `ItemNotFound` |
| Line `quantity` | Positive | `InvalidQuantity` |
| Line `unit` | Converts to the item base unit | `Unit` |
| Line `unit_price` | Zero or positive | `InvalidAmount` |
| Line total | `quantity * unit_price` does not overflow | `Overflow` |

The draft stores `ordered_at` as `None` and `received_quantity` as `0` on every line
([`src/models/purchase_order_line.rs:5-28`](../src/models/purchase_order_line.rs#L5-L28)).

## Order a purchase order

`order` locks the order row and moves a draft to `ordered`
([`src/services/procurement/order.rs:10-44`](../src/services/procurement/order.rs#L10-L44)).

```rust
let ordered = procurement.order(order.id).await?;

assert_eq!(ordered.status, sirsakratu_laravel::PurchaseOrderStatus::Ordered);
assert!(ordered.ordered_at.is_some());
```

Ordering an already ordered order returns it unchanged. Ordering a `partial`, `received`, or
`cancelled` order fails with `InvalidPurchaseOrderStatus`.

## Cancel a purchase order

`cancel_po` accepts a `draft` or `ordered` order. A `cancelled` order is returned unchanged; a
`partial` or `received` order cannot be cancelled
([`src/services/procurement/cancel_po.rs:9-41`](../src/services/procurement/cancel_po.rs#L9-L41)).

```rust
let cancelled = procurement.cancel_po(order.id).await?;

assert_eq!(cancelled.status, sirsakratu_laravel::PurchaseOrderStatus::Cancelled);
```

Cancelling an ordered order keeps `ordered_at`; it only changes the status.

## Receive a delivery

`receive` posts one delivery against an ordered or partially received purchase order
([`src/services/procurement/receive.rs:11-195`](../src/services/procurement/receive.rs#L11-L195)).

```rust
use sirsakratu_laravel::{NewReceipt, NewReceiptLine};

let line_id = procurement.po_lines(order.id).await?[0].id;

let result = procurement
    .receive(NewReceipt::new(
        "grn-2026-001",
        order.id,
        "store:pusat",
        vec![NewReceiptLine::new(line_id, 4_000, "g", 4_000, 0, 120)],
    ))
    .await?;

assert_eq!(result.receipt.status, sirsakratu_laravel::ReceiptStatus::Posted);
assert_eq!(result.lines[0].accepted_quantity, 4_000);
assert!(result.lines[0].movement_id.is_some());
assert_eq!(
    result.purchase_order.status,
    sirsakratu_laravel::PurchaseOrderStatus::Partial
);
```

`NewReceiptLine::new` takes the purchase order line, the delivered quantity and unit, the
accepted and rejected quantity in the item base unit, and the cost per base unit
([`src/support/types/new_receipt_line.rs:18-36`](../src/support/types/new_receipt_line.rs#L18-L36)).

| Field | Unit | Effect |
| --- | --- | --- |
| `quantity` | `unit` | Validated for conversion; not cross-checked against accepted and rejected |
| `accepted_quantity` | Item base unit | Added to `received_quantity` and posted to the ledger |
| `rejected_quantity` | Item base unit | Stored; never posted to the ledger |
| `unit_cost` | Minor unit per base unit | Stored on the receipt line; not sent to the ledger |

The requested quantity is `accepted_quantity + rejected_quantity`. It may not exceed the
base-unit quantity still open on the line
([`src/services/procurement/receive.rs:96-117`](../src/services/procurement/receive.rs#L96-L117)).
When an accepted quantity is positive, the item must have a `ledger_key`; otherwise the call
fails with `MissingLedgerKey` and the transaction rolls back
([`src/services/procurement/receive.rs:136-144`](../src/services/procurement/receive.rs#L136-L144)).

## Receive in two parts

The purchase order becomes `partial` after the first accepted delivery and `received` when the
base-unit total reaches the ordered total
([`src/services/procurement/receive.rs:156-184`](../src/services/procurement/receive.rs#L156-L184)).

```rust
let first = procurement
    .receive(NewReceipt::new(
        "grn-2026-001",
        order.id,
        "store:pusat",
        vec![NewReceiptLine::new(line_id, 4_000, "g", 4_000, 500, 120)],
    ))
    .await?;

assert_eq!(first.purchase_order.status, sirsakratu_laravel::PurchaseOrderStatus::Partial);

let second = procurement
    .receive(NewReceipt::new(
        "grn-2026-002",
        order.id,
        "store:pusat",
        vec![NewReceiptLine::new(line_id, 6_000, "g", 6_000, 0, 120)],
    ))
    .await?;

assert_eq!(second.purchase_order.status, sirsakratu_laravel::PurchaseOrderStatus::Received);
```

The rejected quantity counts toward the over-receive check of the same call but is not added to
`received_quantity`. Only accepted quantity advances the line, so rejected units remain available
for a later delivery.

## Handle rejected goods

Rejected goods are stored on the receipt line and left out of the ledger. The line's
`movement_id` stays `None` when nothing was accepted
([`src/services/procurement/receive.rs:136-150`](../src/services/procurement/receive.rs#L136-L150)).

```rust
let result = procurement
    .receive(NewReceipt::new(
        "grn-2026-003",
        order.id,
        "store:pusat",
        vec![NewReceiptLine::new(line_id, 1_000, "g", 0, 1_000, 120)],
    ))
    .await?;

assert_eq!(result.lines[0].movement_id, None);
assert_eq!(result.purchase_order.status, sirsakratu_laravel::PurchaseOrderStatus::Ordered);
```

The status stays `ordered` when the receipt accepted nothing, because `received_quantity` did not
change.

## Repeat a receipt key

Receiving the same key twice returns the stored receipt and the current purchase order. It does
not create a second receipt and does not post stock again.

```rust
let first = procurement.receive(receipt.clone()).await?;
let second = procurement.receive(receipt).await?;

assert_eq!(second.receipt.id, first.receipt.id);
assert_eq!(second.lines.len(), first.lines.len());
```

The replay does not compare the new payload with the stored one. A different purchase order,
outlet, or set of lines under the same key is ignored
([`src/services/procurement/receive.rs:34-47`](../src/services/procurement/receive.rs#L34-L47)).
Treat the receipt key as the idempotency key of the delivery.

## Create a supplier bill

`create_bill` inserts an open bill. When the bill names a purchase order, the supplier and
currency must match that order
([`src/services/procurement/create_bill.rs:9-50`](../src/services/procurement/create_bill.rs#L9-L50)).

```rust
use laravel::time::Timestamp;
use sirsakratu_laravel::NewBill;

let due: Timestamp = laravel::now().into();

let bill = procurement
    .create_bill(
        NewBill::new("bill-2026-001", supplier_id, 1_200_000, "IDR", due).po(order.id),
    )
    .await?;

assert_eq!(bill.status, sirsakratu_laravel::BillStatus::Open);
assert_eq!(bill.po_id, Some(order.id));
```

The amount is positive and stored as an integer in the currency minor unit. The package does not
derive the amount from the purchase order, the receipts, or the accepted quantities.

## Pay a bill in parts

`pay_bill` locks the bill, sums the existing payments, rejects an overpayment, then inserts the
payment and updates the status
([`src/services/procurement/pay_bill.rs:12-77`](../src/services/procurement/pay_bill.rs#L12-L77)).

```rust
let partial = procurement.pay_bill(bill.id, 400_000, Some("transfer-1")).await?;
assert_eq!(partial.status, sirsakratu_laravel::BillStatus::Partial);

let paid = procurement.pay_bill(bill.id, 800_000, None).await?;
assert_eq!(paid.status, sirsakratu_laravel::BillStatus::Paid);
```

The payment amount must be positive and at most the remaining balance. The reference is optional;
it is trimmed, an empty reference becomes `None`, and a reference longer than 255 bytes fails with
`InvalidKey` ([`src/support/normalize_reference.rs:5-22`](../src/support/normalize_reference.rs#L5-L22)).
A payment against a `paid` or `void` bill fails with `BillNotPayable`.

## Void a bill

`void_bill` accepts only an `open` bill with no payments
([`src/services/procurement/void_bill.rs:9-53`](../src/services/procurement/void_bill.rs#L9-L53)).

```rust
let voided = procurement.void_bill(bill.id).await?;
assert_eq!(voided.status, sirsakratu_laravel::BillStatus::Void);
```

A bill with a payment cannot be voided, because the package does not reverse payments. Voiding an
already voided bill returns it unchanged.

## Read methods

| Method | Returns | Order |
| --- | --- | --- |
| `find_po(po_id)` | `Option<PurchaseOrder>` | Single row |
| `po_lines(po_id)` | `Vec<PurchaseOrderLine>` | `id` ascending |
| `find_receipt(receipt_id)` | `Option<Receipt>` | Single row |
| `receipt_lines(receipt_id)` | `Vec<ReceiptLine>` | `id` ascending |
| `find_bill(bill_id)` | `Option<Bill>` | Single row |
| `bill_payments(bill_id)` | `Vec<BillPayment>` | `id` ascending |

Source: [`src/services/procurement/find.rs:6-51`](../src/services/procurement/find.rs#L6-L51).
The find methods do not load lines or payments; call the list method separately.

## A complete purchase

The owner packages create the supplier and the item. This package creates the order and posts
the delivery and the payment.

```rust
use jambubiji_laravel::Ledger;
use laravel::time::Timestamp;
use nanasmadu_laravel::{Catalog, NewItem};
use salakbali_laravel::{ContactKind, Contacts, NewContact};
use sirsakratu_laravel::{
    NewBill, NewPurchaseOrder, NewPurchaseOrderLine, NewReceipt, NewReceiptLine, Procurement,
};

let supplier_id = Contacts::new()
    .create(NewContact::new(ContactKind::Supplier, "Kopi Nusantara"))
    .await?
    .id;

let item_id = Catalog::new()
    .create_item(NewItem::ingredient("arabica", "Arabica", "g", "stock:arabica"))
    .await?
    .id;

let procurement = Procurement::new();

let order = procurement
    .create_po(
        NewPurchaseOrder::new("po-2026-001", supplier_id, "store:pusat", "IDR")
            .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 120_000)),
    )
    .await?;

let order = procurement.order(order.id).await?;
let line_id = procurement.po_lines(order.id).await?[0].id;

let first = procurement
    .receive(NewReceipt::new(
        "grn-2026-001",
        order.id,
        "store:pusat",
        vec![NewReceiptLine::new(line_id, 4_000, "g", 4_000, 0, 120)],
    ))
    .await?;

assert_eq!(first.purchase_order.status, sirsakratu_laravel::PurchaseOrderStatus::Partial);

let second = procurement
    .receive(NewReceipt::new(
        "grn-2026-002",
        order.id,
        "store:pusat",
        vec![NewReceiptLine::new(line_id, 6_000, "g", 6_000, 0, 120)],
    ))
    .await?;

assert_eq!(second.purchase_order.status, sirsakratu_laravel::PurchaseOrderStatus::Received);

let balance = Ledger::new().balance("stock:arabica", "store:pusat").await?;
assert_eq!(balance.map(|row| row.quantity), Some(10_000));

let due: Timestamp = laravel::now().into();
let bill = procurement
    .create_bill(NewBill::new("bill-2026-001", supplier_id, 1_200_000, "IDR", due).po(order.id))
    .await?;

let bill = procurement.pay_bill(bill.id, 1_200_000, Some("transfer-1")).await?;
assert_eq!(bill.status, sirsakratu_laravel::BillStatus::Paid);
```

## Sources

- `src/services/procurement/create_po.rs:10-79`
- `src/services/procurement/order.rs:10-44`
- `src/services/procurement/cancel_po.rs:9-41`
- `src/services/procurement/receive.rs:11-195`
- `src/services/procurement/create_bill.rs:9-50`
- `src/services/procurement/pay_bill.rs:12-77`
- `src/services/procurement/void_bill.rs:9-53`
- `src/services/procurement/find.rs:6-51`
- `src/support/types/new_purchase_order.rs:24-60`
- `src/support/types/new_purchase_order_line.rs:14-24`
- `src/support/types/new_receipt.rs:22-42`
- `src/support/types/new_receipt_line.rs:18-36`
- `src/support/types/new_bill.rs:20-44`
- `tests/procurement.rs:77-443`
