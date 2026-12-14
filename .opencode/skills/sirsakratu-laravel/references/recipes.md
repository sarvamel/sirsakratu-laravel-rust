# Recipes

Scope: task-level recipes for `sirsakratu-laravel` `0.1.1`. Version: `0.1.1` (`6b120a6`).
Mirrors: [`docs/usage.md`](../../../../docs/usage.md).

## Create a purchase order

```rust
use sirsakratu_laravel::{NewPurchaseOrder, NewPurchaseOrderLine, Procurement};

let order = Procurement::new()
    .create_po(
        NewPurchaseOrder::new("po-1", supplier_id, "store:pusat", "IDR")
            .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 120_000)),
    )
    .await?;

assert_eq!(order.status, sirsakratu_laravel::PurchaseOrderStatus::Draft);
```

## Create a multi-line order

```rust
let order = Procurement::new()
    .create_po(
        NewPurchaseOrder::new("po-2", supplier_id, "store:pusat", "IDR")
            .line(NewPurchaseOrderLine::new(beans_id, 10, "kg", 120_000))
            .line(NewPurchaseOrderLine::new(milk_id, 24, "l", 18_000)),
    )
    .await?;

let lines = Procurement::new().po_lines(order.id).await?;
assert_eq!(lines.len(), 2);
```

Every line is inserted in the same transaction as the order
([`src/services/procurement/create_po.rs:46-76`](../../../../src/services/procurement/create_po.rs#L46-L76)).

## Add an expected date and notes

```rust
let order = Procurement::new()
    .create_po(
        NewPurchaseOrder::new("po-3", supplier_id, "store:pusat", "IDR")
            .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 120_000))
            .expected_at(delivery_date)
            .notes("deliver before noon"),
    )
    .await?;

assert_eq!(order.expected_at, Some(delivery_date));
assert_eq!(order.notes.as_deref(), Some("deliver before noon"));
```

## Order a draft

```rust
let ordered = Procurement::new().order(order.id).await?;

assert_eq!(ordered.status, sirsakratu_laravel::PurchaseOrderStatus::Ordered);
assert!(ordered.ordered_at.is_some());
```

## Order twice

`order` returns an already ordered order unchanged. It does not move `ordered_at` forward.

```rust
let first = Procurement::new().order(order.id).await?;
let second = Procurement::new().order(order.id).await?;

assert_eq!(second.status, first.status);
assert_eq!(second.ordered_at, first.ordered_at);
```

## Cancel a draft

```rust
let cancelled = Procurement::new().cancel_po(order.id).await?;

assert_eq!(cancelled.status, sirsakratu_laravel::PurchaseOrderStatus::Cancelled);
assert!(cancelled.ordered_at.is_none());
```

## Cancel an ordered order

```rust
let ordered = Procurement::new().order(order.id).await?;
let cancelled = Procurement::new().cancel_po(ordered.id).await?;

assert_eq!(cancelled.status, sirsakratu_laravel::PurchaseOrderStatus::Cancelled);
assert!(cancelled.ordered_at.is_some());
```

A `partial` or `received` order cannot be cancelled
([`src/services/procurement/cancel_po.rs:21-28`](../../../../src/services/procurement/cancel_po.rs#L21-L28)).

## Receive one delivery

```rust
use sirsakratu_laravel::{NewReceipt, NewReceiptLine};

let line_id = Procurement::new().po_lines(order.id).await?[0].id;

let result = Procurement::new()
    .receive(NewReceipt::new(
        "grn-1",
        order.id,
        "store:pusat",
        vec![NewReceiptLine::new(line_id, 10_000, "g", 10_000, 0, 120)],
    ))
    .await?;

assert_eq!(result.receipt.status, sirsakratu_laravel::ReceiptStatus::Posted);
assert!(result.lines[0].movement_id.is_some());
assert_eq!(
    result.purchase_order.status,
    sirsakratu_laravel::PurchaseOrderStatus::Received
);
```

## Receive in two parts

```rust
let line_id = Procurement::new().po_lines(order.id).await?[0].id;

let first = Procurement::new()
    .receive(NewReceipt::new(
        "grn-1",
        order.id,
        "store:pusat",
        vec![NewReceiptLine::new(line_id, 4_000, "g", 4_000, 0, 120)],
    ))
    .await?;

assert_eq!(first.purchase_order.status, sirsakratu_laravel::PurchaseOrderStatus::Partial);

let second = Procurement::new()
    .receive(NewReceipt::new(
        "grn-2",
        order.id,
        "store:pusat",
        vec![NewReceiptLine::new(line_id, 6_000, "g", 6_000, 0, 120)],
    ))
    .await?;

assert_eq!(second.purchase_order.status, sirsakratu_laravel::PurchaseOrderStatus::Received);
```

## Receive with rejected goods

Rejected goods never enter stock. The accepted quantity is added to the line; the rejected
quantity is stored on the receipt line.

```rust
let result = Procurement::new()
    .receive(NewReceipt::new(
        "grn-3",
        order.id,
        "store:pusat",
        vec![NewReceiptLine::new(line_id, 1_000, "g", 700, 300, 120)],
    ))
    .await?;

assert_eq!(result.lines[0].accepted_quantity, 700);
assert_eq!(result.lines[0].rejected_quantity, 300);
assert!(result.lines[0].movement_id.is_some());
```

When nothing is accepted, `movement_id` stays `None`
([`src/services/procurement/receive.rs:136-150`](../../../../src/services/procurement/receive.rs#L136-L150)).

## Retry a receipt key

```rust
let first = Procurement::new().receive(receipt.clone()).await?;
let second = Procurement::new().receive(receipt).await?;

assert_eq!(second.receipt.id, first.receipt.id);
assert_eq!(second.lines.len(), first.lines.len());
```

The replay ignores the new payload. Do not reuse a key for a different delivery.

## Recover from an over-receive

Read the line, compute the remaining base quantity, and send a smaller accepted and rejected sum.

```rust
use sirsakratu_laravel::SirsakError;

let error = Procurement::new().receive(receipt).await.unwrap_err();

if let SirsakError::OverReceive { line, requested, remaining } = error {
    eprintln!("line {line}: requested {requested}, remaining {remaining}");
}
```

The remaining quantity is in the item base unit. The purchase order line was not mutated by the
failed call, because the transaction rolled back
([`src/services/procurement/receive.rs:110-117`](../../../../src/services/procurement/receive.rs#L110-L117)).

## Create a bill with the purchase order

```rust
use laravel::time::Timestamp;
use sirsakratu_laravel::NewBill;

let due: Timestamp = laravel::now().into();

let bill = Procurement::new()
    .create_bill(NewBill::new("bill-1", supplier_id, 1_200_000, "IDR", due).po(order.id))
    .await?;

assert_eq!(bill.status, sirsakratu_laravel::BillStatus::Open);
assert_eq!(bill.po_id, Some(order.id));
```

The supplier and currency must match the order. A mismatch returns `NotSupplier` or
`InvalidCurrency` ([`src/services/procurement/create_bill.rs:20-33`](../../../../src/services/procurement/create_bill.rs#L20-L33)).

## Create a bill without a purchase order

```rust
let bill = Procurement::new()
    .create_bill(NewBill::new("bill-2", supplier_id, 480_000, "IDR", due))
    .await?;

assert_eq!(bill.po_id, None);
```

## Pay in two parts

```rust
let partial = Procurement::new().pay_bill(bill.id, 400_000, Some("transfer-1")).await?;
assert_eq!(partial.status, sirsakratu_laravel::BillStatus::Partial);

let paid = Procurement::new().pay_bill(bill.id, 800_000, None).await?;
assert_eq!(paid.status, sirsakratu_laravel::BillStatus::Paid);
```

## Pay the rest

`pay_bill` accepts any positive amount up to the remaining balance. The exact remaining amount
sets `paid`; a smaller amount sets `partial`.

```rust
let payments = Procurement::new().bill_payments(bill.id).await?;
let paid: i64 = payments.iter().map(|payment| payment.amount).sum();
let remaining = bill.amount - paid;

let settled = Procurement::new().pay_bill(bill.id, remaining, Some("transfer-2")).await?;
assert_eq!(settled.status, sirsakratu_laravel::BillStatus::Paid);
```

## Void a bill

```rust
let voided = Procurement::new().void_bill(bill.id).await?;
assert_eq!(voided.status, sirsakratu_laravel::BillStatus::Void);
```

A bill with a payment cannot be voided, and the package does not reverse a payment
([`src/services/procurement/void_bill.rs:30-41`](../../../../src/services/procurement/void_bill.rs#L30-L41)).

## Recover from a voided bill

```rust
use sirsakratu_laravel::SirsakError;

let error = Procurement::new().pay_bill(bill.id, 1, None).await.unwrap_err();

assert!(matches!(error, SirsakError::BillNotPayable { .. }));
```

Create a new bill for the same supplier if the obligation still exists.

## Read an order and its lines

```rust
let order = Procurement::new().find_po(po_id).await?;
let lines = Procurement::new().po_lines(po_id).await?;
```

`find_po` returns `Option`; `po_lines` returns an empty vector when the order has no lines. The
list is ordered by `id`, which is the write order
([`src/services/procurement/find.rs:6-22`](../../../../src/services/procurement/find.rs#L6-L22)).

## Read a receipt and its lines

```rust
let receipt = Procurement::new().find_receipt(receipt_id).await?;
let lines = Procurement::new().receipt_lines(receipt_id).await?;
```

## Read a bill and its payments

```rust
let bill = Procurement::new().find_bill(bill_id).await?;
let payments = Procurement::new().bill_payments(bill_id).await?;

let total: i64 = payments.iter().map(|payment| payment.amount).sum();
```

## Compute the remaining quantity

The package's `base_quantity` helper is private. Use `sawomatang-laravel` directly with the same
registry and rounding.

```rust
use sawomatang_laravel::{Quantity, Rounding, UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();
let ordered = Quantity::new(line.quantity, UnitCode::new(&line.unit)?)
    .convert_to(&registry, &UnitCode::new(&item.base_unit)?, Rounding::HalfUp)?
    .amount();

let remaining = ordered - line.received_quantity;
```

The package uses the same registry and `Rounding::HalfUp`
([`src/services/procurement/mod.rs:78-86`](../../../../src/services/procurement/mod.rs#L78-L86)).

## Render a status

```rust
assert_eq!(
    sirsakratu_laravel::PurchaseOrderStatus::Partial.as_str(),
    "partial"
);
assert_eq!(sirsakratu_laravel::BillStatus::Paid.as_str(), "paid");
```

## Check whether an order is open for receiving

```rust
use sirsakratu_laravel::PurchaseOrderStatus;

let open = matches!(
    order.status,
    PurchaseOrderStatus::Ordered | PurchaseOrderStatus::Partial
);

assert!(open);
```

Only these two states pass the check in `receive`
([`src/services/procurement/receive.rs:51-61`](../../../../src/services/procurement/receive.rs#L51-L61)).

## Sources

- `src/services/procurement/create_po.rs:10-79`
- `src/services/procurement/order.rs:10-44`
- `src/services/procurement/cancel_po.rs:9-41`
- `src/services/procurement/receive.rs:11-195`
- `src/services/procurement/create_bill.rs:9-50`
- `src/services/procurement/pay_bill.rs:12-77`
- `src/services/procurement/void_bill.rs:9-53`
- `src/services/procurement/find.rs:6-51`
- `src/support/types/*.rs`
- `tests/procurement.rs:77-443`
