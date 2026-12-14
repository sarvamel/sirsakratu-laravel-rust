# API

Scope: the public surface of `sirsakratu-laravel` `0.1.1`: models, status enums, input types,
`Procurement` methods, and the provider. Version: `0.1.1` (`6b120a6`).
Mirrors: [`docs/usage.md`](../../../../docs/usage.md), [`docs/errors.md`](../../../../docs/errors.md).

All types below are re-exported from the crate root
([`src/lib.rs:26-33`](../../../../src/lib.rs#L26-L33)).

## Models

### `PurchaseOrder`

[`src/models/purchase_order.rs:36-61`](../../../../src/models/purchase_order.rs#L36-L61)

| Field | Type | Notes |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `key` | `String` | Unique, 1 to 150 bytes |
| `supplier_contact_id` | `i64` | Salakbali contact ID |
| `outlet_key` | `String` | Receiving outlet or store |
| `status` | `PurchaseOrderStatus` | Default `Draft` |
| `currency` | `String` | Three-letter code |
| `ordered_at` | `Option<Timestamp>` | Set when ordered |
| `expected_at` | `Option<Timestamp>` | Optional |
| `notes` | `Option<String>` | Optional |
| `created_at` | `Timestamp` | Framework timestamp |
| `updated_at` | `Timestamp` | Framework timestamp |

### `PurchaseOrderStatus`

[`src/models/purchase_order.rs:9-33`](../../../../src/models/purchase_order.rs#L9-L33)

| Variant | Stored string |
| --- | --- |
| `Draft` | `draft` |
| `Ordered` | `ordered` |
| `Partial` | `partial` |
| `Received` | `received` |
| `Cancelled` | `cancelled` |

`as_str()` returns the stored string.

### `PurchaseOrderLine`

[`src/models/purchase_order_line.rs:5-28`](../../../../src/models/purchase_order_line.rs#L5-L28)

| Field | Type | Notes |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `po_id` | `i64` | Owning order |
| `item_id` | `i64` | Nanasmadu item ID |
| `quantity` | `i64` | In `unit` |
| `unit` | `String` | Ordered unit |
| `unit_price` | `i64` | Minor unit per `unit` |
| `line_total` | `i64` | `quantity * unit_price` |
| `received_quantity` | `i64` | In item base unit, default `0` |
| `created_at` | `Timestamp` | Framework timestamp |
| `updated_at` | `Timestamp` | Framework timestamp |

### `Receipt`

[`src/models/receipt.rs:28-49`](../../../../src/models/receipt.rs#L28-L49)

| Field | Type | Notes |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `key` | `String` | Unique |
| `po_id` | `i64` | Owning order |
| `outlet_key` | `String` | Receiving outlet or store |
| `received_at` | `Timestamp` | Set by `NewReceipt::new` |
| `status` | `ReceiptStatus` | Default `Posted` |
| `notes` | `Option<String>` | Optional |
| `created_at` | `Timestamp` | Framework timestamp |
| `updated_at` | `Timestamp` | Framework timestamp |

### `ReceiptStatus`

[`src/models/receipt.rs:11-24`](../../../../src/models/receipt.rs#L11-L24)

| Variant | Stored string |
| --- | --- |
| `Posted` | `posted` |

There is no draft or reversed state at this version.

### `ReceiptLine`

[`src/models/receipt_line.rs:5-29`](../../../../src/models/receipt_line.rs#L5-L29)

| Field | Type | Notes |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `receipt_id` | `i64` | Owning receipt |
| `po_line_id` | `i64` | Purchase order line |
| `item_id` | `i64` | Copied from the purchase order line |
| `quantity` | `i64` | In `unit` |
| `unit` | `String` | Delivered unit |
| `accepted_quantity` | `i64` | Item base unit |
| `rejected_quantity` | `i64` | Item base unit |
| `unit_cost` | `i64` | Minor unit per base unit |
| `movement_id` | `Option<i64>` | Ledger movement when accepted |
| `created_at` | `Timestamp` | Framework timestamp |

### `Bill`

[`src/models/bill.rs:33-56`](../../../../src/models/bill.rs#L33-L56)

| Field | Type | Notes |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `key` | `String` | Unique |
| `supplier_contact_id` | `i64` | Salakbali contact ID |
| `po_id` | `Option<i64>` | Optional purchase order |
| `amount` | `i64` | Positive, minor unit |
| `currency` | `String` | Three-letter code |
| `due_at` | `Timestamp` | Required |
| `status` | `BillStatus` | Default `Open` |
| `created_at` | `Timestamp` | Framework timestamp |
| `updated_at` | `Timestamp` | Framework timestamp |

### `BillStatus`

[`src/models/bill.rs:9-30`](../../../../src/models/bill.rs#L9-L30)

| Variant | Stored string |
| --- | --- |
| `Open` | `open` |
| `Partial` | `partial` |
| `Paid` | `paid` |
| `Void` | `void` |

### `BillPayment`

[`src/models/bill_payment.rs:5-17`](../../../../src/models/bill_payment.rs#L5-L17)

| Field | Type | Notes |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `bill_id` | `i64` | Owning bill |
| `amount` | `i64` | Positive, minor unit |
| `paid_at` | `Timestamp` | Set by the service |
| `reference` | `Option<String>` | Trimmed, at most 255 bytes |

## Input types

### `NewPurchaseOrder`

[`src/support/types/new_purchase_order.rs:5-60`](../../../../src/support/types/new_purchase_order.rs#L5-L60)

| Item | Signature |
| --- | --- |
| Constructor | `NewPurchaseOrder::new(key, supplier_contact_id, outlet_key, currency)` |
| Builder | `.line(NewPurchaseOrderLine)` |
| Builder | `.expected_at(Timestamp)` |
| Builder | `.notes(impl Into<String>)` |

Fields: `key`, `supplier_contact_id`, `outlet_key`, `currency`, `expected_at`, `notes`, `lines`.
The constructor leaves `expected_at` and `notes` as `None` and `lines` empty.

### `NewPurchaseOrderLine`

[`src/support/types/new_purchase_order_line.rs:14-24`](../../../../src/support/types/new_purchase_order_line.rs#L14-L24)

| Item | Signature |
| --- | --- |
| Constructor | `NewPurchaseOrderLine::new(item_id, quantity, unit, unit_price)` |

Fields: `item_id`, `quantity`, `unit`, `unit_price`.

### `NewReceipt`

[`src/support/types/new_receipt.rs:22-42`](../../../../src/support/types/new_receipt.rs#L22-L42)

| Item | Signature |
| --- | --- |
| Constructor | `NewReceipt::new(key, po_id, outlet_key, lines)` |
| Builder | `.notes(impl Into<String>)` |

Fields: `key`, `po_id`, `outlet_key`, `received_at`, `notes`, `lines`. The constructor sets
`received_at` to `laravel::now()` and leaves `notes` as `None`.

### `NewReceiptLine`

[`src/support/types/new_receipt_line.rs:18-36`](../../../../src/support/types/new_receipt_line.rs#L18-L36)

| Item | Signature |
| --- | --- |
| Constructor | `NewReceiptLine::new(po_line_id, quantity, unit, accepted_quantity, rejected_quantity, unit_cost)` |

Fields: `po_line_id`, `quantity`, `unit`, `accepted_quantity`, `rejected_quantity`, `unit_cost`.
Accepted and rejected are in the item base unit.

### `NewBill`

[`src/support/types/new_bill.rs:20-44`](../../../../src/support/types/new_bill.rs#L20-L44)

| Item | Signature |
| --- | --- |
| Constructor | `NewBill::new(key, supplier_contact_id, amount, currency, due_at)` |
| Builder | `.po(po_id)` |

Fields: `key`, `supplier_contact_id`, `po_id`, `amount`, `currency`, `due_at`. The constructor
leaves `po_id` as `None`.

### `ReceiptResult`

[`src/support/types/receipt_result.rs:5-12`](../../../../src/support/types/receipt_result.rs#L5-L12)

| Field | Type |
| --- | --- |
| `receipt` | `Receipt` |
| `lines` | `Vec<ReceiptLine>` |
| `purchase_order` | `PurchaseOrder` |

## Service

`Procurement` is zero-sized and `Copy`
([`src/services/procurement/mod.rs:19-28`](../../../../src/services/procurement/mod.rs#L19-L28)).

```rust
pub struct Procurement;

impl Procurement {
    pub fn new() -> Self;
}
```

## Methods

| Method | Signature | Returns |
| --- | --- | --- |
| `create_po` | `async fn create_po(&self, input: NewPurchaseOrder)` | `SirsakResult<PurchaseOrder>` |
| `order` | `async fn order(&self, po_id: i64)` | `SirsakResult<PurchaseOrder>` |
| `cancel_po` | `async fn cancel_po(&self, po_id: i64)` | `SirsakResult<PurchaseOrder>` |
| `receive` | `async fn receive(&self, input: NewReceipt)` | `SirsakResult<ReceiptResult>` |
| `create_bill` | `async fn create_bill(&self, input: NewBill)` | `SirsakResult<Bill>` |
| `pay_bill` | `async fn pay_bill(&self, bill_id: i64, amount: i64, reference: Option<&str>)` | `SirsakResult<Bill>` |
| `void_bill` | `async fn void_bill(&self, bill_id: i64)` | `SirsakResult<Bill>` |
| `find_po` | `async fn find_po(&self, po_id: i64)` | `SirsakResult<Option<PurchaseOrder>>` |
| `po_lines` | `async fn po_lines(&self, po_id: i64)` | `SirsakResult<Vec<PurchaseOrderLine>>` |
| `find_receipt` | `async fn find_receipt(&self, receipt_id: i64)` | `SirsakResult<Option<Receipt>>` |
| `receipt_lines` | `async fn receipt_lines(&self, receipt_id: i64)` | `SirsakResult<Vec<ReceiptLine>>` |
| `find_bill` | `async fn find_bill(&self, bill_id: i64)` | `SirsakResult<Option<Bill>>` |
| `bill_payments` | `async fn bill_payments(&self, bill_id: i64)` | `SirsakResult<Vec<BillPayment>>` |

### Behavior per method

| Method | Behavior |
| --- | --- |
| `create_po` | Validates and inserts a draft order and its lines in one transaction |
| `order` | Locks the order; draft becomes ordered; ordered is a no-op; other states fail |
| `cancel_po` | Locks the order; draft or ordered becomes cancelled; cancelled is a no-op; partial or received fail |
| `receive` | Locks the order and each line; posts accepted stock; idempotent by receipt key |
| `create_bill` | Validates and inserts an open bill; checks supplier and currency when a PO is named |
| `pay_bill` | Locks the bill; rejects overpayment; inserts a payment; sets partial or paid |
| `void_bill` | Locks the bill; voids an open unpaid bill; void is a no-op |
| `find_*` | Single-row read |
| `po_lines`, `receipt_lines`, `bill_payments` | List read ordered by `id` |

## No integration surface

At `0.1.1` the crate exports no typed IDs, no `Has*` traits, no column helpers, and no batch
loaders. A consumer table that refers to an outlet, supplier, item, order, or bill stores a plain
`i64` and calls the matching `find_*` method.

## Errors

`SirsakResult<T>` is `Result<T, SirsakError>` (`src/error.rs:1-2`). `SirsakError` has 25 variants;
`Unit`, `Ledger`, and `Database` carry nested errors. See
[errors-and-pitfalls.md](errors-and-pitfalls.md#error-contract) for the trigger and recovery of
each variant.

## Provider

```rust
use laravel::Application;
use sirsakratu_laravel::SirsakratuServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SirsakratuServiceProvider);
    })
    .create();
```

Source: [`src/provider.rs:4-14`](../../../../src/provider.rs#L4-L14). The provider adds the embedded
migration directory and calls `discover`.

## Example

```rust,no_run
use sirsakratu_laravel::{NewPurchaseOrder, NewPurchaseOrderLine, Procurement};

async fn example() -> laravel::Result<()> {
    let order = Procurement::new()
        .create_po(
            NewPurchaseOrder::new("po-1", supplier_id, "store:pusat", "IDR")
                .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 120_000)),
        )
        .await?;

    let lines = Procurement::new().po_lines(order.id).await?;
    assert_eq!(lines[0].line_total, 1_200_000);

    Ok(())
}
```

## Sources

- `src/lib.rs:1-33`, `src/provider.rs:1-15`, `src/error.rs:1-159`
- `src/models/purchase_order.rs:1-61`, `src/models/purchase_order_line.rs:1-28`,
  `src/models/receipt.rs:1-49`, `src/models/receipt_line.rs:1-29`,
  `src/models/bill.rs:1-56`, `src/models/bill_payment.rs:1-17`
- `src/support/types/*.rs`, `src/services/procurement/*.rs`
- `tests/procurement.rs:1-443`
