# sirsakratu-laravel-rust

Purchase orders, goods receipts, supplier bills, and supplier payments for
[Laravel for Rust](https://crates.io/crates/laravel-rust). `Procurement` checks the supplier and
the item through the owner packages, converts ordered and delivered quantities to the item base
unit through `sawomatang`, and posts accepted stock through `jambubiji`.

- Crate: `sirsakratu-laravel` (library `sirsakratu_laravel`)
- Provider: `SirsakratuServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Version: `0.1.8` at commit `6b120a6`

## What it owns

| Table | Row |
| --- | --- |
| `sirsakratu_purchase_orders` | A purchase order header: supplier, outlet, currency, status, dates |
| `sirsakratu_po_lines` | One ordered item line with unit, price, line total, received quantity |
| `sirsakratu_receipts` | A posted delivery against one purchase order |
| `sirsakratu_receipt_lines` | One delivered line with accepted, rejected, cost, movement |
| `sirsakratu_bills` | A supplier invoice, optionally tied to a purchase order |
| `sirsakratu_bill_payments` | One payment against a bill |

Source: [`database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:1-113`](database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs#L1-L113).

The package does not own supplier contacts, items, units, or the stock ledger. It reads suppliers
and contacts from `salakbali-laravel`, items from `nanasmadu-laravel`, units from
`sawomatang-laravel`, currencies from `dukupalembang-laravel`, and stock from
`jambubiji-laravel`. The supplier column and the item column are plain integers with no cross
package foreign key.

## Install

```toml
[dependencies]
sirsakratu-laravel = "0.1"
```

Enable one `laravel-rust` driver in the application. The crate also exposes the driver features
`sqlite`, `postgres`, and `mysql` for building the package alone
([`Cargo.toml:53-56`](Cargo.toml#L53-L56)).

Register the providers in dependency order. `SirsakratuServiceProvider` adds the six package
migrations and calls `discover` ([`src/provider.rs:4-14`](src/provider.rs#L4-L14)).

```rust
use laravel::Application;
use sirsakratu_laravel::SirsakratuServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SirsakratuServiceProvider);
    })
    .create();
```

The test harness in this repository registers `SawomatangServiceProvider`,
`SalakbaliServiceProvider`, `NanasmaduServiceProvider`, `JambubijiServiceProvider`, and
`SirsakratuServiceProvider` ([`tests/common/mod.rs:9-19`](tests/common/mod.rs#L9-L19)).

## Quick start

The supplier must be a `ContactKind::Supplier` contact and the item must exist with a base unit.
Both IDs come from the owner packages.

```rust
use laravel::time::Timestamp;
use sirsakratu_laravel::{
    NewBill, NewPurchaseOrder, NewPurchaseOrderLine, NewReceipt, NewReceiptLine, Procurement,
};

let procurement = Procurement::new();

let order = procurement
    .create_po(
        NewPurchaseOrder::new("po-2026-001", supplier_id, "store:pusat", "IDR")
            .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 120_000)),
    )
    .await?;

let order = procurement.order(order.id).await?;
let line_id = procurement.po_lines(order.id).await?[0].id;

let receipt = procurement
    .receive(NewReceipt::new(
        "grn-2026-001",
        order.id,
        "store:pusat",
        vec![NewReceiptLine::new(line_id, 4_000, "g", 4_000, 0, 120)],
    ))
    .await?;

assert_eq!(receipt.purchase_order.status, sirsakratu_laravel::PurchaseOrderStatus::Partial);

let due: Timestamp = laravel::now().into();
let bill = procurement
    .create_bill(NewBill::new("bill-2026-001", supplier_id, 480_000, "IDR", due).po(order.id))
    .await?;

let bill = procurement.pay_bill(bill.id, 200_000, Some("transfer-1")).await?;
```

## Receive a delivery

`receive` takes a stable receipt key, the purchase order ID, the receiving outlet, and one or
more lines ([`src/services/procurement/receive.rs:17-195`](src/services/procurement/receive.rs#L17-L195)).

- Only an `ordered` or `partial` purchase order can be received
  ([`src/services/procurement/receive.rs:51-61`](src/services/procurement/receive.rs#L51-L61)).
- `accepted_quantity` and `rejected_quantity` are in the item base unit. Accepted goods write one
  `receive` movement; rejected goods never enter stock
  ([`src/services/procurement/receive.rs:136-150`](src/services/procurement/receive.rs#L136-L150)).
- The requested quantity is `accepted + rejected`. It may not exceed the base-unit quantity still
  open on the purchase order line
  ([`src/services/procurement/receive.rs:96-117`](src/services/procurement/receive.rs#L96-L117)).
- An item used for an accepted quantity must have a `ledger_key`; otherwise the call fails with
  `MissingLedgerKey` ([`src/services/procurement/receive.rs:137-137`](src/services/procurement/receive.rs#L137-L137)).
- Repeating a receipt key returns the stored receipt, its lines, and the current purchase order.
  It does not post stock again
  ([`src/services/procurement/receive.rs:34-47`](src/services/procurement/receive.rs#L34-L47)).
- The purchase order becomes `received` when every line has received its full base-unit
  quantity, and `partial` when some quantity remains
  ([`src/services/procurement/receive.rs:156-184`](src/services/procurement/receive.rs#L156-L184)).

The call returns `ReceiptResult`, not a bare `Receipt`: the value carries the receipt, the written
lines, and the purchase order
([`src/support/types/receipt_result.rs:5-12`](src/support/types/receipt_result.rs#L5-L12)).

## Supplier bills

A bill starts `open`. A payment raises it to `partial`, and the payment that covers the remaining
amount raises it to `paid` ([`src/services/procurement/pay_bill.rs:17-77`](src/services/procurement/pay_bill.rs#L17-L77)).
A bill that names a purchase order must use the same supplier and the same currency as that order
([`src/services/procurement/create_bill.rs:20-33`](src/services/procurement/create_bill.rs#L20-L33)).
A bill can be voided only while it is `open` and has no payments
([`src/services/procurement/void_bill.rs:14-53`](src/services/procurement/void_bill.rs#L14-L53)).

The bill total is independent of the received value. The package does not compute the bill from
the purchase order lines or the accepted quantities.

## Lifecycle

| Status | Can order | Can cancel | Can receive | Can pay |
| --- | --- | --- | --- | --- |
| `draft` | Yes | Yes | No | n/a |
| `ordered` | No-op | Yes | Yes | n/a |
| `partial` | No | No | Yes | n/a |
| `received` | No | No | No | n/a |
| `cancelled` | No | No-op | No | n/a |

| Bill status | Can pay | Can void |
| --- | --- | --- |
| `open` | Yes | Yes |
| `partial` | Yes | No |
| `paid` | No | No |
| `void` | No | No-op |

`order` on an `ordered` purchase order returns it unchanged; `cancel_po` on a `cancelled` order
returns it unchanged; `void_bill` on a `void` bill returns it unchanged
([`src/services/procurement/order.rs:18-39`](src/services/procurement/order.rs#L18-L39),
[`src/services/procurement/cancel_po.rs:18-37`](src/services/procurement/cancel_po.rs#L18-L37),
[`src/services/procurement/void_bill.rs:18-20`](src/services/procurement/void_bill.rs#L18-L20)).

## Rules

| Value | Rule | Anchor |
| --- | --- | --- |
| Purchase order key | Trimmed, 1 to 150 bytes, no whitespace, unique | `src/support/normalize_key.rs:3-13` |
| Receipt key | Same key rule, unique | `src/support/normalize_key.rs:3-13` |
| Bill key | Same key rule, unique | `src/support/normalize_key.rs:3-13` |
| Outlet key | Trimmed, 1 to 191 bytes, no whitespace | `src/support/normalize_outlet.rs:3-13` |
| Currency | Three ASCII uppercase letters through `Currency::new`; the exponent is not stored | `src/support/normalize_currency.rs:5-12` |
| Ordered quantity | Positive | `src/support/positive.rs:3-9` |
| Unit price | Zero or positive | `src/support/cost.rs:3-9` |
| Bill amount | Positive | `src/support/amount.rs:3-9` |
| Payment amount | Positive and at most the remaining balance | `src/services/procurement/pay_bill.rs:18-52` |
| Accepted and rejected quantity | Zero or positive; their sum must be positive | `src/services/procurement/receive.rs:96-104` |
| Payment reference | Trimmed; empty becomes `None`; at most 255 bytes | `src/support/normalize_reference.rs:5-22` |
| Unit conversion | `UnitRegistry::standard`, `Rounding::HalfUp` | `src/services/procurement/mod.rs:78-86` |
| Line total | `quantity * unit_price` with checked arithmetic | `src/services/procurement/create_po.rs:39-41` |

`unit_price`, `line_total`, `amount`, `unit_cost`, and payment amounts are integers in the
currency minor unit. The package does not scale them by the currency exponent.

## API

`Procurement` is a zero-size service. Every method takes `&self`; create one value and reuse it
([`src/services/procurement/mod.rs:19-28`](src/services/procurement/mod.rs#L19-L28)).

| Method | Returns | Purpose |
| --- | --- | --- |
| `new()` | `Procurement` | Create the service |
| `create_po(NewPurchaseOrder)` | `PurchaseOrder` | Insert a draft order and its lines |
| `order(po_id)` | `PurchaseOrder` | Move a draft order to `ordered` |
| `cancel_po(po_id)` | `PurchaseOrder` | Cancel a draft or ordered order |
| `receive(NewReceipt)` | `ReceiptResult` | Post a delivery and its stock |
| `create_bill(NewBill)` | `Bill` | Insert an open supplier bill |
| `pay_bill(bill_id, amount, reference)` | `Bill` | Record a part or full payment |
| `void_bill(bill_id)` | `Bill` | Void an open, unpaid bill |
| `find_po(po_id)` | `Option<PurchaseOrder>` | Read an order |
| `po_lines(po_id)` | `Vec<PurchaseOrderLine>` | Read lines in write order |
| `find_receipt(receipt_id)` | `Option<Receipt>` | Read a receipt |
| `receipt_lines(receipt_id)` | `Vec<ReceiptLine>` | Read receipt lines in write order |
| `find_bill(bill_id)` | `Option<Bill>` | Read a bill |
| `bill_payments(bill_id)` | `Vec<BillPayment>` | Read payments in write order |

The public types are re-exported from the crate root
([`src/lib.rs:26-33`](src/lib.rs#L26-L33)).

## Errors

Every fallible call returns `SirsakResult<T>`, which is `Result<T, SirsakError>`
([`src/error.rs:1-2`](src/error.rs#L1-L2)). `SirsakError` has 25 variants. Input validation and
missing rows use their own variants; storage failures use `Database`; the unit package and the
ledger keep their own nested errors ([`src/error.rs:5-138`](src/error.rs#L5-L138)).

`unpack` restores a `SirsakError`, a `LedgerError`, or a `SawoError` from the framework error and
falls back to `Database` for everything else ([`src/error.rs:146-159`](src/error.rs#L146-L159)).
Match on the variants you handle; the message text is not a contract.

## Things to know

| Observation | Effect | Anchor |
| --- | --- | --- |
| `ReceiptStatus` has only `Posted` | Every stored receipt is posted; there is no draft receipt | `src/models/receipt.rs:6-24` |
| The delivered `quantity` and `unit` are converted but not compared to accepted and rejected | The accepted and rejected values are authoritative | `src/services/procurement/receive.rs:119-133` |
| A receipt replay ignores the new payload | The stored receipt and its current order are returned | `src/services/procurement/receive.rs:34-47` |
| The supplier lookup ignores `Contact.active` | An inactive supplier can be used | `src/services/procurement/mod.rs:38-50` |
| Duplicate key checks run before the write lock or transaction | A race surfaces as `Database`, not `DuplicateKey` | `src/services/procurement/create_po.rs:22-28` |
| `create_bill` is not transactional | A concurrent supplier or currency change can pass the check | `src/services/procurement/create_bill.rs:20-50` |
| `unit_cost` is stored on the receipt line but not sent to the ledger | The stock movement carries quantity only | `src/services/procurement/receive.rs:120-143` |
| A bill can name a purchase order that is still a draft | Receiving and billing are independent | `src/services/procurement/create_bill.rs:20-33` |
| A bill is not created by receiving | The application creates it separately | `src/services/procurement/create_bill.rs:14-50` |
| A reference longer than 255 bytes returns `InvalidKey` | The variant names a key, not a reference | `src/support/normalize_reference.rs:15-19` |
| The currency exponent is discarded | Only the three-letter code is stored | `src/support/normalize_currency.rs:5-12` |
| `CHANGELOG.md` has no `0.1.1` entry | Do not infer `0.1.1` changes from it | `CHANGELOG.md:7-18` |
| `build.rs` watches `tests/database/migrations` | The path is absent; the watch is a no-op | `build.rs:1-7` |
| There are no events | Callers cannot subscribe to a procurement transition | `src/lib.rs:20-33` |

These are behavior notes at commit `6b120a6`. They are not fixed by this documentation.

## Tests

The integration suite covers a full order and receive flow, partial deliveries, over-receive,
draft rejection, receipt idempotency, rejected goods, bill payments, overpayment, duplicate keys,
currency mismatch, cancellation, and voiding
([`tests/procurement.rs:77-443`](tests/procurement.rs#L77-L443)).

```sh
cargo test -p sirsakratu-laravel --all-targets --features sqlite
cargo test -p sirsakratu-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Observed at `6b120a6` on 2026-12-14: 16 integration tests and 1 doctest pass; format and clippy
are clean.

## Compatibility

| Item | Value |
| --- | --- |
| Rust | 1.99 or newer |
| Edition | 2024 |
| `laravel-rust` | 0.3.0 |
| `salakbali-laravel` | 0.1.8 |
| `nanasmadu-laravel` | 0.1.8 |
| `sawomatang-laravel` | 0.1.8 |
| `dukupalembang-laravel` | 0.1.8 |
| `jambubiji-laravel` | 0.1.8 |
| Drivers | `sqlite`, `postgres`, `mysql` |

CI runs the suite on SQLite, PostgreSQL 18, MySQL 8.4, the playground, Rust 1.99, and the package
list ([`.github/workflows/ci.yml:20-164`](.github/workflows/ci.yml#L20-L164)).

## Documentation

- [Introduction](docs/introduction.md)
- [Installation](docs/installation.md)
- [Usage](docs/usage.md)
- [Architecture](docs/architecture.md)
- [Errors](docs/errors.md)
- [Compatibility](docs/compatibility.md)
- [Usage skill](.opencode/skills/sirsakratu-laravel/SKILL.md)

## License

MIT. See [LICENSE.md](LICENSE.md).
