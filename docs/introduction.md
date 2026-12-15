# Introduction

`sirsakratu-laravel` gives a Laravel for Rust application purchase orders, goods receipts,
supplier bills, and supplier payments. It converts quantities through `sawomatang`, checks
suppliers through `salakbali-laravel`, checks items through `nanasmadu-laravel`, and posts
accepted stock through `jambubiji-laravel`. It does not own contacts, items, units, or the stock
ledger.

Package `sirsakratu-laravel` `0.1.8` (commit `6b120a6`, no tag), Rust `1.99`, analyzed
`2026-12-14`.

## Who this is for

The package serves an application that buys stock from suppliers and needs to answer five
questions:

- What did we order, from which supplier, for which outlet, and at what price?
- What arrived, how much was accepted, and how much was rejected?
- How much of each ordered line is still open?
- What does the supplier say we owe, and what have we paid?
- Which stock movement came from a delivery?

The reader is expected to know the `laravel-rust` application builder, service providers,
migrations, and the owner packages used for contacts and items. The package does not teach the
framework or the owner packages.

## Three documents

- **README** is the front page: scope, install, quick start, rules, and links.
- **docs/usage.md** is the task guide: one section per operation, plus a complete purchase.
- **the skill** in `.opencode/skills/sirsakratu-laravel/` is the agent reference: exact
  signatures, footguns, internals, and the evidence ledger.

This page explains the model. It is the shortest path to deciding whether the package fits.

## What the package does not do

- It does not create suppliers, items, units, or ledger accounts. Those rows belong to
  `salakbali-laravel`, `nanasmadu-laravel`, `sawomatang-laravel`, and `jambubiji-laravel`.
- It does not reverse a receipt, a stock movement, a bill, or a payment. `void_bill` only flips
  a bill that has no payment.
- It does not derive a bill from a purchase order, a receipt, or accepted quantities. The bill
  amount is supplied by the caller.
- It does not value stock. A receipt line stores `unit_cost`, but the ledger movement carries the
  accepted quantity only.
- It does not support purchase returns, debit notes, price lists, approval flows, or landed cost.
- It does not store a draft receipt. `ReceiptStatus` has one variant, `Posted`.
- It does not publish events. There is no listener hook for an order, receipt, or payment.
- It does not expose typed IDs or consumer traits. Consumer tables store raw `i64` IDs.
- It does not check that a bill is due, that a due date is in the future, or that a bill matches
  the received value of its purchase order.

## The service

`Procurement` is a zero-size service. Construct it once with `Procurement::new()` and reuse the
value; every method takes `&self`
([`src/services/procurement/mod.rs:19-28`](../src/services/procurement/mod.rs#L19-L28)).

The methods split into four groups:

| Group | Methods | Effect |
| --- | --- | --- |
| Purchase | `create_po`, `order`, `cancel_po` | Create a draft order and move it through its lifecycle |
| Receipt | `receive` | Post a delivery and accepted stock |
| Billing | `create_bill`, `pay_bill`, `void_bill` | Record what is owed and what is paid |
| Reads | `find_po`, `po_lines`, `find_receipt`, `receipt_lines`, `find_bill`, `bill_payments` | Read stored rows |

## Provider

`SirsakratuServiceProvider` embeds the migration directory and calls `discover`
([`src/provider.rs:4-14`](../src/provider.rs#L4-L14)). Register it after the providers for
`sawomatang-laravel`, `salakbali-laravel`, `nanasmadu-laravel`, and `jambubiji-laravel`, because
`receive` calls the item, contact, unit, and ledger services at runtime
([`src/services/procurement/receive.rs:106-144`](../src/services/procurement/receive.rs#L106-L144)).

## Money and quantities

Every amount is an `i64` in the smallest unit of the order currency. The package never uses a
floating point number. The currency is validated by `dukupalembang-laravel` and only its
three-letter code is stored ([`src/support/normalize_currency.rs:5-12`](../src/support/normalize_currency.rs#L5-L12)).

Quantities are integers too. An order line stores the ordered `quantity` and its `unit`; a
receipt line stores the delivered `quantity` and `unit`, plus `accepted_quantity` and
`rejected_quantity` in the item base unit. The package converts to the base unit with
`UnitRegistry::standard` and `Rounding::HalfUp`
([`src/services/procurement/mod.rs:78-86`](../src/services/procurement/mod.rs#L78-L86)).

## Purchase flow

1. Create a draft purchase order with one or more lines. Each line names an item, a quantity, a
   unit, and a unit price.
2. Order the purchase order. The status becomes `ordered` and `ordered_at` is filled.
3. Receive one or more deliveries. Each delivery has a stable key, one or more lines, and an
   accepted and rejected quantity per line.
4. The purchase order becomes `partial` after the first accepted delivery and `received` when
   every line has arrived in full.
5. Create a supplier bill, optionally tied to the purchase order.
6. Pay the bill in one or more parts. The bill becomes `partial` and then `paid`.

```text
purchase order (draft)
  └── ordered
        ├── receipt (partial) ── accepted stock movement
        │     └── receipt (received)
        └── bill (open -> partial -> paid)
              └── payment
```

A delivery is idempotent by receipt key. A purchase order line is locked during a receipt, so two
deliveries cannot both take the last remaining quantity
([`src/services/procurement/receive.rs:80-117`](../src/services/procurement/receive.rs#L80-L117)).

## Where to go next

- First install: [installation.md](installation.md).
- First working call: [usage.md](usage.md#create-a-purchase-order).
- Daily operations: [usage.md](usage.md#a-complete-purchase).
- Failure handling: [errors.md](errors.md).
- Design and concurrency: [architecture.md](architecture.md).
- Versions and known drift: [compatibility.md](compatibility.md).

## Sources

- `src/lib.rs:1-33`
- `src/services/procurement/mod.rs:19-86`
- `src/services/procurement/create_po.rs:10-79`
- `src/services/procurement/receive.rs:11-195`
- `src/services/procurement/pay_bill.rs:12-77`
- `src/models/purchase_order.rs:9-61`, `src/models/receipt.rs:11-49`,
  `src/models/bill.rs:9-56`
- `src/support/normalize_currency.rs:5-12`,
  `src/support/normalize_key.rs:5-13`, `src/support/normalize_outlet.rs:5-13`
- `database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:1-113`
