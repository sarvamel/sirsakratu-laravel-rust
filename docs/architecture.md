# Architecture

`Procurement` is a thin service over six tables. It reads suppliers, items, units, currencies, and
the ledger through the owner packages, and it writes only its own rows and one ledger movement per
accepted receipt line.

## Crate map

| Path | Role |
| --- | --- |
| `src/lib.rs` | Re-exports the service, models, inputs, result, errors, and provider |
| `src/provider.rs` | Embeds the migration directory and calls `discover` |
| `src/error.rs` | `SirsakError`, `SirsakResult`, and `unpack` |
| `src/models/` | One model per file; status enums live with their model |
| `src/services/procurement/` | One method per file, plus shared loaders |
| `src/support/` | Validators, the location helper, and the input types |
| `database/migrations/` | The six tables |
| `tests/procurement.rs` | Integration tests for the full flow |

`src/lib.rs` exposes `SirsakError`, `SirsakResult`, `SirsakratuServiceProvider`, `Procurement`,
the six models, and the input types ([`src/lib.rs:20-33`](../src/lib.rs#L20-L33)).

## Schema

### `sirsakratu_purchase_orders`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | integer | Primary key |
| `key` | varchar(191) | Unique |
| `supplier_contact_id` | big integer | No foreign key; owner is Salakbali |
| `outlet_key` | varchar(191) | Receiving outlet or store |
| `status` | varchar | `draft`, `ordered`, `partial`, `received`, `cancelled` |
| `currency` | varchar(3) | Three-letter code |
| `ordered_at` | timestamp | Null while draft |
| `expected_at` | timestamp | Nullable |
| `notes` | text | Nullable |
| `created_at`, `updated_at` | timestamp | Framework timestamps |

Index: `(supplier_contact_id, status)`. Source:
[`database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:5-20`](../database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs#L5-L20).

### `sirsakratu_po_lines`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | integer | Primary key |
| `po_id` | big integer | Foreign key to `sirsakratu_purchase_orders`, cascade on delete |
| `item_id` | big integer | No foreign key; owner is Nanasmadu |
| `quantity` | big integer | In `unit` |
| `unit` | varchar | Ordered unit |
| `unit_price` | big integer | Minor unit per `unit` |
| `line_total` | big integer | `quantity * unit_price` |
| `received_quantity` | big integer | Default `0`, in the item base unit |
| `created_at`, `updated_at` | timestamp | Framework timestamps |

Indexes: `po_id` and `item_id`. Source:
[`database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:22-40`](../database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs#L22-L40).

### `sirsakratu_receipts`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | integer | Primary key |
| `key` | varchar(191) | Unique |
| `po_id` | big integer | Foreign key to `sirsakratu_purchase_orders`, cascade on delete |
| `outlet_key` | varchar(191) | Receiving outlet or store |
| `received_at` | timestamp | Set by `NewReceipt::new` |
| `status` | varchar | Always `posted` at this version |
| `notes` | text | Nullable |
| `created_at`, `updated_at` | timestamp | Framework timestamps |

Index: `po_id`. Source:
[`database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:42-58`](../database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs#L42-L58).

### `sirsakratu_receipt_lines`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | integer | Primary key |
| `receipt_id` | big integer | Foreign key to `sirsakratu_receipts`, cascade on delete |
| `po_line_id` | big integer | No foreign key; validated by the service |
| `item_id` | big integer | Copied from the purchase order line |
| `quantity` | big integer | In `unit` |
| `unit` | varchar | Delivered unit |
| `accepted_quantity` | big integer | Item base unit |
| `rejected_quantity` | big integer | Item base unit |
| `unit_cost` | big integer | Minor unit per base unit |
| `movement_id` | big integer | Nullable; `None` when nothing was accepted |
| `created_at` | timestamp | Framework timestamp |

Indexes: `receipt_id` and `po_line_id`. Source:
[`database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:60-80`](../database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs#L60-L80).

### `sirsakratu_bills`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | integer | Primary key |
| `key` | varchar(191) | Unique |
| `supplier_contact_id` | big integer | No foreign key; owner is Salakbali |
| `po_id` | big integer | Nullable; no foreign key |
| `amount` | big integer | Positive; minor unit |
| `currency` | varchar(3) | Three-letter code |
| `due_at` | timestamp | Required, not validated against now |
| `status` | varchar | `open`, `partial`, `paid`, `void` |
| `created_at`, `updated_at` | timestamp | Framework timestamps |

Indexes: `(supplier_contact_id, status)` and `po_id`. Source:
[`database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:82-97`](../database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs#L82-L97).

### `sirsakratu_bill_payments`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | integer | Primary key |
| `bill_id` | big integer | Foreign key to `sirsakratu_bills`, cascade on delete |
| `amount` | big integer | Positive; minor unit |
| `paid_at` | timestamp | Set by the service |
| `reference` | varchar | Nullable; at most 255 bytes after trim |

Index: `bill_id`. Source:
[`database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:99-113`](../database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs#L99-L113).

## Write paths

### Create a purchase order

Validation runs before the transaction: key, outlet, currency, supplier lookup, empty-line check,
duplicate key check, then one pass over the lines for item lookup, positive quantity, cost, unit
conversion, and line total. The transaction inserts the order and then the lines
([`src/services/procurement/create_po.rs:12-79`](../src/services/procurement/create_po.rs#L12-L79)).

The supplier and item lookups are reads outside the transaction. A supplier or item deactivated
between the read and the insert is still used.

### Order and cancel

Both methods open a transaction, lock the purchase order row with `lock_for_update`, check the
status, and run one update
([`src/services/procurement/order.rs:14-43`](../src/services/procurement/order.rs#L14-L43),
[`src/services/procurement/cancel_po.rs:14-40`](../src/services/procurement/cancel_po.rs#L14-L40)).
The lock serializes two callers on the same order.

### Receive

`receive` is the longest path
([`src/services/procurement/receive.rs:17-195`](../src/services/procurement/receive.rs#L17-L195)):

1. Normalize the receipt key and the outlet key.
2. Reject an empty line list.
3. Open a transaction.
4. Look up the receipt key. If it exists, return the stored receipt, its lines, and the current
   order without writing.
5. Lock the purchase order; reject a status other than `ordered` or `partial`.
6. Check the receipt key again; insert the receipt row.
7. For each input line: lock the purchase order line, check that it belongs to the order,
   validate accepted and rejected, reject an empty line, load the item, convert the ordered
   quantity to base units, compare the requested quantity with the remaining base quantity,
   validate the delivered unit, validate the cost, insert the receipt line.
8. For an accepted quantity above zero: require a ledger key, apply one `receive` movement with
   an idempotency key, and store the movement ID on the line.
9. Increment `received_quantity` on the purchase order line.
10. Recompute the base-unit ordered and received totals across every line and set the order status
    to `ordered`, `partial`, or `received`.
11. Return the receipt, the written lines, and the order.

The ledger call uses the item `ledger_key`, the location helper, the accepted quantity, the
reference `po:{order.key}`, and the idempotency key
`sirsakratu:receipt:{receipt.key}:line:{line.id}`
([`src/services/procurement/receive.rs:136-150`](../src/services/procurement/receive.rs#L136-L150)).

### Bills

`create_bill` validates the key, currency, amount, and supplier. When a purchase order is named, it
reads the order and checks the supplier and currency. It then checks the duplicate key and inserts
the bill ([`src/services/procurement/create_bill.rs:14-50`](../src/services/procurement/create_bill.rs#L14-L50)).
There is no transaction and no row lock on this path.

`pay_bill` locks the bill, rejects a non-payable status, sums the existing payments, computes the
remaining amount, rejects an overpayment, inserts the payment, and sets `partial` or `paid`
([`src/services/procurement/pay_bill.rs:17-77`](../src/services/procurement/pay_bill.rs#L17-L77)).

`void_bill` locks the bill, returns an already void bill, rejects a non-open bill, rejects a bill
with any payment, and sets `void`
([`src/services/procurement/void_bill.rs:14-53`](../src/services/procurement/void_bill.rs#L14-L53)).

## Concurrency

| Path | Lock | Effect |
| --- | --- | --- |
| `order`, `cancel_po` | Purchase order row | Serializes status changes on one order |
| `receive` | Purchase order row, then each purchase order line | Serializes deliveries on one order and one line |
| `pay_bill`, `void_bill` | Bill row | Serializes payments and voiding on one bill |
| `create_po`, `create_bill` | None | A duplicate race reaches the unique index and surfaces as `Database` |

The receipt key lookup at the start of `receive` runs before the order lock. Two concurrent calls
with the same new key can both pass that lookup; the second reaches the unique index on
`sirsakratu_receipts.key` and fails with `Database`. The idempotent replay path is reliable only
after the first receipt commits.

SQLite serializes writers, so `lock_for_update` does not provide a separate row lock there. The
suite passes on SQLite; CI also runs PostgreSQL and MySQL
([`.github/workflows/ci.yml:55-120`](../.github/workflows/ci.yml#L55-L120)).

## No event

The package dispatches no events. A caller that needs to react to a receipt, a payment, or a
status change must poll, or wrap the service call and act after it returns. There is no
after-commit hook ([`src/lib.rs:20-33`](../src/lib.rs#L20-L33)).

## Error boundary

Service methods return `SirsakResult<T>`. Inside a transaction they build `laravel::Result` and
end with `crate::error::unpack`, which restores a `SirsakError`, a `LedgerError`, or a `SawoError`
from the framework error and falls back to `Database`
([`src/error.rs:146-159`](../src/error.rs#L146-L159)). The nested `Unit` and `Ledger` variants keep
the owner package error, so a caller can inspect it.

## Dependency direction

```text
application
  └── sirsakratu-laravel
        ├── salakbali-laravel   (supplier contacts)
        ├── nanasmadu-laravel   (items and base units)
        ├── sawomatang-laravel  (unit conversion)
        ├── dukupalembang-laravel (currency)
        └── jambubiji-laravel   (stock ledger)
```

The package never asks an owner package to know about procurement. It stores owner IDs as plain
integers and performs owner lookups through the owner service. There are no cross-package foreign
keys except the internal ones between the six procurement tables.

## Build

`build.rs` asks Cargo to rebuild when `database/migrations` or `tests/database/migrations` changes
([`build.rs:1-7`](../build.rs#L1-L7)). The second path does not exist in this repository, so that
watch is a no-op. The first path is the one that matters for the embedded migration.

## Sources

- `src/lib.rs:1-33`, `src/provider.rs:1-15`, `src/error.rs:1-159`
- `src/models/*.rs`, `src/support/*.rs`, `src/support/types/*.rs`
- `src/services/procurement/*.rs`
- `database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:1-113`
- `tests/procurement.rs:1-443`, `tests/common/mod.rs:1-40`
- `build.rs:1-7`, `.github/workflows/ci.yml:1-164`
