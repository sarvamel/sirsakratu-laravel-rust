# Errors and pitfalls

Scope: the error contract, retry matrix, and behavior traps of `sirsakratu-laravel` `0.1.1`.
Version: `0.1.1` (`6b120a6`).
Mirrors: [`docs/errors.md`](../../../../docs/errors.md).

## Error contract

`SirsakResult<T>` is `Result<T, SirsakError>`
([`src/error.rs:1-2`](../../../../src/error.rs#L1-L2)). Match the variant and its fields; the
`Display` text is not stable.

## Where each variant comes from

### Input shape

| Variant | Trigger | Anchor |
| --- | --- | --- |
| `InvalidKey` | Key empty, over 150 bytes, or containing whitespace; outlet key over 191 bytes or containing whitespace; reference over 255 bytes | `src/support/normalize_key.rs:5-13`, `src/support/normalize_outlet.rs:5-13`, `src/support/normalize_reference.rs:15-19` |
| `InvalidAmount` | Unit price below zero; bill or payment amount at or below zero | `src/support/cost.rs:3-9`, `src/support/amount.rs:3-9` |
| `InvalidQuantity` | Ordered quantity at or below zero; accepted or rejected below zero; a quantity sum overflows | `src/support/positive.rs:3-9`, `src/support/non_negative.rs:3-9` |
| `Overflow` | `quantity * unit_price` overflows | `src/services/procurement/create_po.rs:39-41` |
| `InvalidCurrency` | `dukupalembang-laravel` rejects the code, or a bill currency differs from the order | `src/support/normalize_currency.rs:5-12`, `src/services/procurement/create_bill.rs:27-32` |
| `EmptyPurchaseOrder` | The order has no lines | `src/services/procurement/create_po.rs:18-20` |
| `EmptyReceipt` | The receipt has no lines | `src/services/procurement/receive.rs:29-31` |
| `EmptyReceiptLine` | Accepted plus rejected is zero | `src/services/procurement/receive.rs:102-104` |

### State and rows

| Variant | Trigger | Anchor |
| --- | --- | --- |
| `ContactNotFound` | The supplier ID does not exist | `src/services/procurement/mod.rs:38-50` |
| `NotSupplier` | The contact is not a supplier, or a bill names a different supplier | `src/services/procurement/mod.rs:45-47`, `src/services/procurement/create_bill.rs:23-25` |
| `ItemNotFound` | The item ID does not exist | `src/services/procurement/mod.rs:30-36` |
| `DuplicateKey` | A pre-check finds the key | `src/services/procurement/create_po.rs:22-28`, `src/services/procurement/create_bill.rs:35-37` |
| `PurchaseOrderNotFound` | The order ID does not exist | `src/services/procurement/mod.rs:52-58` |
| `InvalidPurchaseOrderStatus` | The order status blocks the action | `src/services/procurement/order.rs:21-29`, `src/services/procurement/cancel_po.rs:21-28`, `src/services/procurement/receive.rs:51-61` |
| `PurchaseOrderLineNotFound` | The receipt names a missing line | `src/services/procurement/receive.rs:81-86` |
| `LineNotInOrder` | The line belongs to another order | `src/services/procurement/receive.rs:88-94` |
| `OverReceive` | Requested exceeds the base-unit remaining | `src/services/procurement/receive.rs:110-117` |
| `BillNotFound` | The bill ID does not exist | `src/services/procurement/mod.rs:69-76` |
| `BillNotPayable` | The bill is `paid` or `void` | `src/services/procurement/pay_bill.rs:24-30` |
| `BillNotVoidable` | The bill is not `open`, or has a payment | `src/services/procurement/void_bill.rs:22-40` |
| `Overpayment` | The payment exceeds the remaining balance | `src/services/procurement/pay_bill.rs:50-52` |

### Storage and owners

| Variant | Trigger | Anchor |
| --- | --- | --- |
| `MissingLedgerKey` | An accepted line uses an item without `ledger_key` | `src/services/procurement/receive.rs:137-137` |
| `Unit` | `sawomatang-laravel` rejects a unit or conversion | `src/error.rs:129-131` |
| `Ledger` | `jambubiji-laravel` rejects a movement | `src/error.rs:132-134` |
| `Database` | Framework or database error, or an unmapped error | `src/error.rs:135-137`, `src/error.rs:146-159` |

## Recovery table

| Variant | Recovery |
| --- | --- |
| `InvalidKey` | Trim and shorten the input; remove whitespace from keys and outlet keys |
| `InvalidQuantity` | Send a positive ordered quantity and non-negative accepted and rejected |
| `InvalidAmount` | Send a positive bill or payment amount; a unit price may be zero |
| `Overflow` | Split the line or lower the quantity or price |
| `InvalidCurrency` | Use three ASCII uppercase letters; use the order currency on the bill |
| `DuplicateKey` | Treat the existing row as the result, or use a new key |
| `ContactNotFound` | Create the supplier contact through Salakbali |
| `NotSupplier` | Use a `ContactKind::Supplier` contact; use the order supplier on the bill |
| `ItemNotFound` | Create the item through Nanasmadu |
| `MissingLedgerKey` | Give the item a ledger key before receiving accepted stock |
| `EmptyPurchaseOrder` | Add at least one line |
| `PurchaseOrderNotFound` | Check the ID; the order may have been deleted |
| `InvalidPurchaseOrderStatus` | Read the status; order only a draft, cancel only draft or ordered, receive only ordered or partial |
| `PurchaseOrderLineNotFound` | Re-read the lines; the line may have been deleted |
| `LineNotInOrder` | Use a line that belongs to the receipt's purchase order |
| `OverReceive` | Re-read the remaining base quantity and send a smaller request |
| `EmptyReceipt` | Add at least one line |
| `EmptyReceiptLine` | Accept or reject a positive quantity |
| `BillNotFound` | Check the ID |
| `BillNotPayable` | Do not pay a `paid` or `void` bill |
| `BillNotVoidable` | Void only an open bill with no payments |
| `Overpayment` | Re-read the remaining balance and pay at most that amount |
| `Unit` | Use a unit known to `sawomatang-laravel` that converts to the item base unit |
| `Ledger` | Inspect the nested `LedgerError`; check the item ledger key and location |
| `Database` | Log the inner error; retry only a transient failure or a known duplicate race |

## Retry rules

### `create_po` and `create_bill` are not idempotent

A retry after an ambiguous failure can create a second row if the first call did not commit. The
duplicate pre-check makes a retry safe only when the first call committed. Use a unique key and
treat `DuplicateKey` as success.

### A duplicate race returns `Database`

The pre-check is not a lock. Two concurrent creates with the same key pass it, and the second
hits the unique index. The database error becomes `Database`. Retry once; the retry sees the
committed row and returns `DuplicateKey`.

### `receive` is idempotent by receipt key

A replay returns the stored receipt, its lines, and the current order
([`src/services/procurement/receive.rs:34-47`](../../../../src/services/procurement/receive.rs#L34-L47)).
A concurrent pair of new calls can still race on the unique key and surface `Database`; retry
once.

### `pay_bill` is not idempotent

Every call inserts a payment row. A retry after a timeout can pay twice when the first call
committed. Add an application-level unique reference check before the call
([`src/services/procurement/pay_bill.rs:54-62`](../../../../src/services/procurement/pay_bill.rs#L54-L62)).

### `void_bill` is idempotent

A void on a `void` bill returns it unchanged
([`src/services/procurement/void_bill.rs:18-20`](../../../../src/services/procurement/void_bill.rs#L18-L20)).
A void on a `paid` or `partial` bill returns `BillNotVoidable`.

## Pitfalls

### P-001: `ReceiptStatus` has only `Posted`

There is no draft receipt. A receipt is written and posted in one transaction
([`src/models/receipt.rs:6-24`](../../../../src/models/receipt.rs#L6-L24)). Do not build a
draft-then-post flow on this version.

### P-002: The delivered quantity is not cross-checked

`receive` validates that the delivered unit converts, but it compares `accepted + rejected` with
the remaining base quantity, not with the converted delivered quantity
([`src/services/procurement/receive.rs:119-133`](../../../../src/services/procurement/receive.rs#L119-L133)).
Treat accepted and rejected as the authoritative values.

### P-003: A receipt replay ignores the new payload

The same key returns the stored receipt even if the purchase order, outlet, or lines differ
([`src/services/procurement/receive.rs:34-47`](../../../../src/services/procurement/receive.rs#L34-L47)).
Use a new key for each delivery.

### P-004: Rejected goods do not lower `received_quantity`

Rejected quantity is stored on the receipt line and never added to the purchase order line
([`src/services/procurement/receive.rs:152-152`](../../../../src/services/procurement/receive.rs#L152-L152)).
Only accepted quantity advances the line.

### P-005: An inactive supplier is accepted

The supplier lookup checks `ContactKind`, not `Contact.active`
([`src/services/procurement/mod.rs:38-50`](../../../../src/services/procurement/mod.rs#L38-L50)).
Check the flag in the application when it matters.

### P-006: A duplicate race surfaces as `Database`

See the retry rules. The pre-check does not lock the key.

### P-007: `create_bill` is not transactional

`create_bill` reads the purchase order, checks supplier and currency, checks the duplicate key,
and inserts the bill without a transaction or a row lock
([`src/services/procurement/create_bill.rs:14-50`](../../../../src/services/procurement/create_bill.rs#L14-L50)).
A concurrent change can pass the check.

### P-008: `unit_cost` does not reach the ledger

The receipt line stores the cost; the ledger call carries the accepted quantity only
([`src/services/procurement/receive.rs:120-144`](../../../../src/services/procurement/receive.rs#L120-L144)).
Stock valuation is external.

### P-009: A bill is independent of the purchase order

The bill amount is a caller input. The package does not derive it from ordered values, received
values, or accepted quantities
([`src/services/procurement/create_bill.rs:14-50`](../../../../src/services/procurement/create_bill.rs#L14-L50)).

### P-010: There is no reversal

A posted receipt cannot be reversed. A paid bill cannot be voided or refunded by this package. A
payment cannot be deleted
([`src/services/procurement/void_bill.rs:14-53`](../../../../src/services/procurement/void_bill.rs#L14-L53)).
Correct with a new document in the application or a manual database fix under your own policy.

### P-011: A long reference is `InvalidKey`

There is no `InvalidReference`. A payment reference over 255 bytes returns `InvalidKey`
([`src/support/normalize_reference.rs:15-19`](../../../../src/support/normalize_reference.rs#L15-L19)).

### P-012: The currency exponent is discarded

`normalize_currency` calls `Currency::new(value, 0)` and stores only `code()`
([`src/support/normalize_currency.rs:5-12`](../../../../src/support/normalize_currency.rs#L5-L12)).
Amounts are plain integers; apply the exponent in the application if you need a display scale.

### P-013: The changelog stops at `0.1.0`

The crate is `0.1.1`. The changelog does not list the `0.1.1` changes; use the git log and the
release commit `029f931` ([`CHANGELOG.md:7-18`](../../../../CHANGELOG.md#L7-L18)).

### P-014: `build.rs` watches an absent path

The second watch is `tests/database/migrations`, which does not exist
([`build.rs:1-7`](../../../../build.rs#L1-L7)). A change under that path would not rebuild the
crate, but the path is unused.

### P-015: There are no events and no typed IDs

The crate exports no events, no typed IDs, and no consumer traits
([`src/lib.rs:20-33`](../../../../src/lib.rs#L20-L33)). Poll the rows and store raw `i64` IDs.

### P-016: A bad supplier masks an empty order

`create_po` looks up the supplier before it checks for lines
([`src/services/procurement/create_po.rs:16-20`](../../../../src/services/procurement/create_po.rs#L16-L20)).
An empty order with a missing supplier returns `ContactNotFound`, not `EmptyPurchaseOrder`.

### P-017: A paid bill is final

`pay_bill` refuses a `paid` bill, and `void_bill` refuses a bill with a payment. There is no
unpay or refund path.

## Deciding what to log

Log the variant, the row IDs in its fields, and the inner error for `Unit`, `Ledger`, and
`Database`. Do not log the whole input on `InvalidKey`; the rejected key may contain sensitive
data. For a duplicate race, log that `Database` followed a create, so an operator can distinguish
it from a connection failure.

## Sources

- `src/error.rs:1-159`
- `src/services/procurement/*.rs`
- `src/support/*.rs`
- `src/models/receipt.rs:6-24`, `src/models/bill.rs:9-30`
- `tests/procurement.rs:142-443`
- `CHANGELOG.md:7-18`, `build.rs:1-7`
