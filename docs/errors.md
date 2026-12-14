# Errors

Every fallible call returns `SirsakResult<T>`, which is `Result<T, SirsakError>`
([`src/error.rs:1-2`](../src/error.rs#L1-L2)). This page lists the 25 variants, the paths that
raise them, and the recovery that works at version `0.1.1`.

## Variants

| Variant | Raised when | Retryable |
| --- | --- | --- |
| `InvalidKey { key }` | A key is empty, over 150 bytes, or contains whitespace; an outlet key is over 191 bytes; a payment reference is over 255 bytes | No |
| `InvalidQuantity(i64)` | A quantity is zero or negative, or a quantity sum overflows | No |
| `InvalidAmount(i64)` | A unit price is negative; a bill or payment amount is zero or negative; a payment sum overflows | No |
| `Overflow { quantity, unit_price }` | A line total overflows `i64` | No |
| `InvalidCurrency { currency, reason }` | The currency fails `dukupalembang-laravel`, or a bill currency differs from its purchase order | No |
| `DuplicateKey { key }` | A pre-check finds the key on a purchase order, receipt, or bill | No |
| `ContactNotFound(i64)` | No contact has the supplier ID | No |
| `NotSupplier(i64)` | The contact is not a supplier, or a bill names a different supplier than its order | No |
| `ItemNotFound(i64)` | No item has the ID | No |
| `MissingLedgerKey(i64)` | An accepted receipt line uses an item without a `ledger_key` | No |
| `EmptyPurchaseOrder { key }` | The order has no lines | No |
| `PurchaseOrderNotFound(i64)` | No purchase order has the ID | No |
| `InvalidPurchaseOrderStatus { id, status, action }` | The order status does not allow `order`, `cancel`, or `receive` | No |
| `PurchaseOrderLineNotFound(i64)` | A receipt names a purchase order line that does not exist | No |
| `LineNotInOrder { line, po }` | A receipt line belongs to another purchase order | No |
| `OverReceive { line, requested, remaining }` | `accepted + rejected` exceeds the base-unit remaining quantity | After correction |
| `EmptyReceipt { key }` | The receipt has no lines | No |
| `EmptyReceiptLine(i64)` | A receipt line accepts and rejects zero | No |
| `BillNotFound(i64)` | No bill has the ID | No |
| `BillNotPayable { id, status }` | A payment targets a `paid` or `void` bill | No |
| `BillNotVoidable { id, status }` | A void targets a non-open bill or a bill with a payment | No |
| `Overpayment { amount, remaining }` | A payment exceeds the remaining balance | After correction |
| `Unit(SawoError)` | `sawomatang-laravel` rejects a unit or a conversion | No |
| `Ledger(LedgerError)` | `jambubiji-laravel` rejects a stock movement | Check the cause |
| `Database(laravel::Error)` | The framework or the database fails, or an error has no more specific type | Check the cause |

Source: [`src/error.rs:5-138`](../src/error.rs#L5-L138).

## Nested errors

`Unit` and `Ledger` keep the owner package error instead of flattening it
([`src/error.rs:129-137`](../src/error.rs#L129-L137)). A caller can inspect the cause:

```rust
match error {
    SirsakError::Unit(error) => { /* sawomatang::SawoError */ }
    SirsakError::Ledger(error) => { /* jambubiji::LedgerError */ }
    SirsakError::Database(error) => { /* laravel::Error */ }
    other => { /* the package's own variants */ }
}
```

`unpack` also restores a nested error when a service returns through the framework result. It
checks `SirsakError`, then `LedgerError`, then `SawoError`, and falls back to `Database`
([`src/error.rs:146-159`](../src/error.rs#L146-L159)). A ledger failure is therefore not hidden
inside `Database` when it reaches `unpack`.

## Message text is not a contract

The `Display` text is for logs. Variants and fields are the contract. For example, a long payment
reference returns `InvalidKey`, not a reference-specific variant
([`src/support/normalize_reference.rs:15-19`](../src/support/normalize_reference.rs#L15-L19)).
Match the variant and read the field you need.

## Status and retry rules

| Situation | Retry | Why |
| --- | --- | --- |
| `DuplicateKey` on a create | No | The key is taken; treat the first call as the result |
| `Database` after a duplicate create race | Once | The first call may have committed; the retry sees the duplicate |
| `Database` after a receipt key race | Once | The first receipt may have committed; the retry returns it |
| `Ledger` after a receipt | Check the cause | The package passes an idempotency key, but the ledger's error decides |
| `OverReceive` | With a smaller quantity | The remaining quantity changed or the input was too large |
| `Overpayment` | With a smaller payment | Read the bill again; the remaining balance changed |
| `BillNotPayable`, `BillNotVoidable` | No | The bill state is final for that action |
| `InvalidPurchaseOrderStatus` | No | The order state is final for that action |
| `Unit` | No | The unit or the conversion is wrong |
| `InvalidKey`, `InvalidQuantity`, `InvalidAmount`, `InvalidCurrency` | No | The input is wrong |

### A duplicate race surfaces as `Database`

`create_po` checks the duplicate key before the transaction, and `create_bill` checks it before
the insert ([`src/services/procurement/create_po.rs:22-28`](../src/services/procurement/create_po.rs#L22-L28),
[`src/services/procurement/create_bill.rs:35-37`](../src/services/procurement/create_bill.rs#L35-L37)).
A concurrent insert with the same key passes both checks and then hits the unique index. The
database error is wrapped as `Database`, not `DuplicateKey`. On a retry, the pre-check sees the
committed row and returns `DuplicateKey`.

### A receipt replay is the idempotent path

`receive` looks up the receipt key before it locks the order
([`src/services/procurement/receive.rs:34-47`](../src/services/procurement/receive.rs#L34-L47)).
Repeating a committed key returns the stored receipt, its lines, and the current order. A
concurrent pair of new calls can still race; the second reaches the unique index and returns
`Database`. Retry once.

### A payment is not idempotent

`pay_bill` inserts a new payment row on every call. There is no idempotency key. A retry after a
timeout can pay twice if the first call committed. Use an application-level guard, such as a
unique transfer reference checked before the call, when a duplicate payment matters.

## Common mistakes

### Matching the formatted message

The message contains IDs and status strings. They are not stable API. Match the variant.

### Treating `NotSupplier` as a missing contact

`ContactNotFound` means the ID does not exist. `NotSupplier` means the contact exists but is not a
`ContactKind::Supplier`; `create_bill` also uses it when the bill supplier differs from the
purchase order supplier ([`src/services/procurement/create_bill.rs:23-25`](../src/services/procurement/create_bill.rs#L23-L25)).
Creating a supplier is a different call in `salakbali-laravel`.

### Expecting `DuplicateKey` from every duplicate

The pre-check is not a lock. A race can surface as `Database`. See above.

### Expecting a receipt replay to validate the new payload

The replay returns the stored receipt without comparing the purchase order, outlet, or lines in
the new input ([`src/services/procurement/receive.rs:34-47`](../src/services/procurement/receive.rs#L34-L47)).
Use a new key for a different delivery.

### Expecting rejected goods to lower `received_quantity`

`rejected_quantity` is stored on the receipt line and never added to
`received_quantity`. It does count toward `accepted + rejected` in the same call, but it does not
reduce the remaining quantity for later deliveries
([`src/services/procurement/receive.rs:96-117`](../src/services/procurement/receive.rs#L96-L117),
[`src/services/procurement/receive.rs:152-152`](../src/services/procurement/receive.rs#L152-L152)).

### Treating `InvalidAmount` as only a negative value

`amount()` rejects `<= 0` for a bill or a payment, so zero is `InvalidAmount`
([`src/support/amount.rs:3-9`](../src/support/amount.rs#L3-L9)). `cost()` accepts zero for a unit
price ([`src/support/cost.rs:3-9`](../src/support/cost.rs#L3-L9)).

### Expecting a reference-specific error

A long payment reference returns `InvalidKey`, the same variant used for order, receipt, and bill
keys ([`src/support/normalize_reference.rs:15-19`](../src/support/normalize_reference.rs#L15-L19)).

### Assuming an inactive supplier is rejected

`supplier` checks `ContactKind` but not `Contact.active`
([`src/services/procurement/mod.rs:38-50`](../src/services/procurement/mod.rs#L38-L50)). An
inactive supplier can be used. Check the flag in the application if it matters.

### Assuming `Database` means only SQL

`Database` also holds any framework error that `unpack` cannot map to a package, ledger, or unit
error ([`src/error.rs:146-159`](../src/error.rs#L146-L159)). Log the inner error before deciding
on a retry.

### Expecting a bill from a receipt

`receive` never creates a bill. `create_bill` is a separate call, and the amount is supplied by
the caller ([`src/services/procurement/create_bill.rs:14-50`](../src/services/procurement/create_bill.rs#L14-L50)).

### Expecting `unit_cost` to reach the ledger

The receipt line stores `unit_cost`, but the ledger call carries the accepted quantity only
([`src/services/procurement/receive.rs:120-144`](../src/services/procurement/receive.rs#L120-L144)).
Stock valuation is not part of this package.

### Expecting events

There are no events. A successful call returns the changed row; a listener is not called.

## Sources

- `src/error.rs:1-159`
- `src/services/procurement/create_po.rs:10-79`
- `src/services/procurement/receive.rs:11-195`
- `src/services/procurement/create_bill.rs:9-50`
- `src/services/procurement/pay_bill.rs:12-77`
- `src/services/procurement/void_bill.rs:9-53`
- `src/support/normalize_key.rs:5-13`, `src/support/normalize_reference.rs:5-22`,
  `src/support/amount.rs:3-9`, `src/support/cost.rs:3-9`
- `tests/procurement.rs:142-443`
