# Internals

Scope: the module layout, write paths, locks, and invariants of `sirsakratu-laravel` `0.1.1`.
Version: `0.1.1` (`6b120a6`).
Mirrors: [`docs/architecture.md`](../../../../docs/architecture.md).

## Module layout

```text
src/
├── lib.rs
├── provider.rs
├── error.rs
├── models/
│   ├── mod.rs
│   ├── purchase_order.rs
│   ├── purchase_order_line.rs
│   ├── receipt.rs
│   ├── receipt_line.rs
│   ├── bill.rs
│   └── bill_payment.rs
├── services/
│   ├── mod.rs
│   └── procurement/
│       ├── mod.rs
│       ├── create_po.rs
│       ├── order.rs
│       ├── cancel_po.rs
│       ├── receive.rs
│       ├── create_bill.rs
│       ├── pay_bill.rs
│       ├── void_bill.rs
│       └── find.rs
└── support/
    ├── mod.rs
    ├── amount.rs
    ├── cost.rs
    ├── location.rs
    ├── non_negative.rs
    ├── normalize_currency.rs
    ├── normalize_key.rs
    ├── normalize_outlet.rs
    ├── normalize_reference.rs
    ├── positive.rs
    └── types/
        ├── mod.rs
        ├── new_purchase_order.rs
        ├── new_purchase_order_line.rs
        ├── new_receipt.rs
        ├── new_receipt_line.rs
        ├── new_bill.rs
        └── receipt_result.rs
```

The module tree is private; the crate root re-exports the public surface
([`src/lib.rs:20-33`](../../../../src/lib.rs#L20-L33)).

## Schema

The migration creates six tables in one `migrate` function
([`database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:1-113`](../../../../database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs#L1-L113)).

| Table | Internal foreign key | Notes |
| --- | --- | --- |
| `sirsakratu_purchase_orders` | None | `key` unique |
| `sirsakratu_po_lines` | `po_id` → orders, cascade | `item_id` is an owner ID with no FK |
| `sirsakratu_receipts` | `po_id` → orders, cascade | `key` unique |
| `sirsakratu_receipt_lines` | `receipt_id` → receipts, cascade | `po_line_id` is checked by the service |
| `sirsakratu_bills` | None | `po_id` nullable, no FK; `key` unique |
| `sirsakratu_bill_payments` | `bill_id` → bills, cascade | `reference` nullable |

There is no cross-package foreign key. `supplier_contact_id` and `item_id` are plain integers so
the owner packages can move rows without a procurement migration.

## Shared loaders

`src/services/procurement/mod.rs` holds the loaders and the conversion helper:

| Function | Behavior | Anchor |
| --- | --- | --- |
| `item` | `Catalog::find_item_by_id`, maps `None` to `ItemNotFound` | `src/services/procurement/mod.rs:30-36` |
| `supplier` | `Contacts::find_by_id`, maps `None` to `ContactNotFound`, checks `Supplier` kind | `src/services/procurement/mod.rs:38-50` |
| `purchase_order` | Reads an order, maps `None` to `PurchaseOrderNotFound` | `src/services/procurement/mod.rs:52-58` |
| `lock_purchase_order` | Same, with `lock_for_update` | `src/services/procurement/mod.rs:60-67` |
| `lock_bill` | Bill read with `lock_for_update` | `src/services/procurement/mod.rs:69-76` |
| `base_quantity` | Converts to the item base unit with `UnitRegistry::standard` and `Rounding::HalfUp` | `src/services/procurement/mod.rs:78-86` |

The item and supplier loaders map owner errors to `Database` with `.into()`, not to `Unit` or
`Ledger`. Only the conversion and the ledger write keep their nested variants.

## Transaction bodies

### `create_po`

`create_po` validates outside the transaction, then inserts the order and its lines inside one
transaction callback
([`src/services/procurement/create_po.rs:12-79`](../../../../src/services/procurement/create_po.rs#L12-L79)).

```text
normalize key, outlet, currency
load supplier
check lines non-empty
check duplicate key
for each line:
    load item
    check positive quantity
    check non-negative unit price
    validate base-unit conversion
    compute line_total with checked_mul
transaction:
    insert order (draft)
    insert each order line
unpack
```

The conversion result is validated but `quantity` and `unit` are stored unchanged. The base-unit
value is recomputed from the order line during a receipt.

### `order` and `cancel_po`

Both open a transaction, lock the order, branch on the status, run one `update!`, and unpack
([`src/services/procurement/order.rs:14-43`](../../../../src/services/procurement/order.rs#L14-L43),
[`src/services/procurement/cancel_po.rs:14-40`](../../../../src/services/procurement/cancel_po.rs#L14-L40)).

`order` treats `Ordered` as a no-op and rejects `Partial`, `Received`, and `Cancelled`. `cancel_po`
treats `Cancelled` as a no-op and rejects `Partial` and `Received`.

### `receive`

`receive` is the only path that writes a ledger movement
([`src/services/procurement/receive.rs:17-195`](../../../../src/services/procurement/receive.rs#L17-L195)).
Its transaction body runs in this order:

1. Look up the receipt key. On a hit, return the stored receipt, its lines, and the order.
2. Lock the order.
3. Reject a status other than `Ordered` or `Partial`.
4. Check the receipt key again and insert the receipt.
5. For each input line:
   - lock the purchase order line;
   - check `po_line.po_id == order.id`;
   - validate accepted and rejected;
   - reject a zero request;
   - load the item;
   - compute the ordered base quantity;
   - compute remaining with `saturating_sub`;
   - reject `requested > remaining`;
   - validate the delivered unit;
   - validate `unit_cost`;
   - insert the receipt line with `movement_id: None`.
6. If accepted is above zero:
   - require `item.ledger_key`;
   - call `Ledger::apply` with the reference `po:{order.key}` and the idempotency key
     `sirsakratu:receipt:{receipt.key}:line:{line.id}`;
   - store the movement ID.
7. Add accepted to `received_quantity`.
8. Re-read all lines of the order, compute base-unit ordered and received totals, and set the
   order status.
9. Return the receipt, the written lines, and the order.

The status rule is `received_total == 0` → `Ordered`, `received_total >= ordered_total` →
`Received`, otherwise `Partial`
([`src/services/procurement/receive.rs:176-184`](../../../../src/services/procurement/receive.rs#L176-L184)).

The ordered total is recomputed from every line, not taken from a stored total. If an order line
was added or changed outside the service, the status reflects the current rows.

### `pay_bill` and `void_bill`

`pay_bill` locks the bill, checks the status, sums the payments, computes the remaining amount,
inserts one payment, and updates the status
([`src/services/procurement/pay_bill.rs:21-73`](../../../../src/services/procurement/pay_bill.rs#L21-L73)).

`void_bill` locks the bill, returns an already void bill, rejects a non-open bill, rejects a bill
with any payment, and sets `void`
([`src/services/procurement/void_bill.rs:15-51`](../../../../src/services/procurement/void_bill.rs#L15-L51)).

## Lock inventory

| Lock | Acquired by | Protects |
| --- | --- | --- |
| Purchase order row | `order`, `cancel_po`, `receive` | Status transitions and receipt totals |
| Purchase order line row | `receive` | Remaining quantity per line |
| Bill row | `pay_bill`, `void_bill` | Payment sum and bill status |

No lock protects `create_po` or `create_bill`. The unique indexes on the keys are the final guard.

The lock order is consistent: `receive` locks the order before any line, and all receipt callers
follow the same order, so two receipts on the same order serialize at the order lock, not at the
lines. `pay_bill` and `void_bill` lock the bill first and then read payments, which are not
locked.

## No event

There is no event module and no after-commit dispatch. The package returns the changed row; a
consumer that needs a side effect runs it after the call returns. A crash between the commit and
the consumer's side effect leaves the two out of sync.

## Error boundary

Each service callback builds `laravel::Result` and ends with `crate::error::unpack` outside the
transaction ([`src/error.rs:146-159`](../../../../src/error.rs#L146-L159)). `unpack` restores a
`SirsakError`, then a `LedgerError`, then a `SawoError`, and falls back to `Database`. This is why
a ledger failure inside a transaction can still reach the caller as `Ledger` rather than
`Database`.

## Build script

`build.rs` prints `cargo::rerun-if-changed` for `database/migrations` and
`tests/database/migrations` ([`build.rs:1-7`](../../../../build.rs#L1-L7)). The second path does
not exist. The migration is embedded through `laravel::db::migrations!` in the provider
([`src/provider.rs:4-4`](../../../../src/provider.rs#L4-L4)).

## Dependency direction

```text
sirsakratu-laravel
  ├── salakbali-laravel
  ├── nanasmadu-laravel
  ├── sawomatang-laravel
  ├── dukupalembang-laravel
  └── jambubiji-laravel
```

The package calls owner services; no owner package knows procurement. The only shared data is the
owner ID stored in a procurement column.

## What the tests prove

`tests/procurement.rs` has 16 tests:

| Test | Proves |
| --- | --- |
| `creates_and_orders_a_purchase_order` | Draft state, line total, ordered state, idempotent order |
| `receives_in_two_deliveries` | Partial then received, base-unit stock balance |
| `rejects_over_receive` | Over-receive, rollback, no stock |
| `rejects_a_draft_purchase_order` | Draft cannot be received |
| `receiving_the_same_key_is_idempotent` | Replay returns one receipt and one movement |
| `rejected_goods_never_enter_stock` | Rejected quantity stays out of the ledger and the line |
| `pays_a_bill_in_two_parts` | Partial then paid, two payments |
| `rejects_an_overpayment` | Overpayment, no payment row, bill stays open |
| `rejects_a_customer_as_supplier` | `NotSupplier` |
| `rejects_duplicate_keys` | Duplicate order and bill keys |
| `bill_currency_must_match_the_purchase_order` | Currency mismatch |
| `cancels_a_draft_purchase_order` | Cancel draft, cancelled is a no-op, receive after cancel fails |
| `cancels_an_ordered_purchase_order` | Cancel ordered, `ordered_at` kept |
| `refuses_to_cancel_after_a_delivery` | Cancel after a receipt fails |
| `voids_an_open_bill` | Void open, void is a no-op, pay after void fails |
| `refuses_to_void_a_bill_with_a_payment` | Void with a payment fails |

`tests/common/mod.rs` registers the owner providers and uses SQLite in memory unless
`TEST_DATABASE_URL` is set ([`tests/common/mod.rs:9-34`](../../../../tests/common/mod.rs#L9-L34)).

## Sources

- `src/lib.rs:1-33`, `src/provider.rs:1-15`, `src/error.rs:1-159`
- `src/services/procurement/mod.rs:1-86`, `src/services/procurement/*.rs`
- `src/models/*.rs`, `src/support/*.rs`, `src/support/types/*.rs`
- `database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:1-113`
- `tests/procurement.rs:1-443`, `tests/common/mod.rs:1-40`
- `build.rs:1-7`
