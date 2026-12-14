---
name: sirsakratu-laravel
description: Use when adding purchase orders, goods receipts, supplier bills, or supplier payments to a Laravel for Rust application with sirsakratu-laravel 0.1.1: create and order a purchase order, receive a delivery with accepted and rejected quantities, create a supplier bill, pay it in parts, or void an unpaid bill.
---

# sirsakratu-laravel usage

Package `sirsakratu-laravel` `0.1.1` (commit `6b120a6`, no tag), Rust `1.99`, analyzed
`2026-12-14`.

## 1. Scope

Use this skill when a Laravel for Rust `0.3.0` application must record what it ordered from a
supplier, what arrived, what the supplier invoiced, and what was paid. The package supplies
`Procurement`, `PurchaseOrder`, `PurchaseOrderLine`, `PurchaseOrderStatus`, `Receipt`,
`ReceiptLine`, `ReceiptStatus`, `Bill`, `BillPayment`, `BillStatus`, `NewPurchaseOrder`,
`NewPurchaseOrderLine`, `NewReceipt`, `NewReceiptLine`, `NewBill`, `ReceiptResult`, and
`SirsakError`.

Do not use it for supplier master data, item master data, units, stock valuation, purchase
returns, debit notes, approval flows, landed cost, or payment reversal. Those belong to
`salakbali-laravel`, `nanasmadu-laravel`, `sawomatang-laravel`, `jambubiji-laravel`, or the
application. The package reads and writes through those owner packages.

## 2. Fast path

1. Add `sirsakratu-laravel = "0.1"` and one `laravel-rust` driver feature.
2. Register `SawomatangServiceProvider`, `SalakbaliServiceProvider`,
   `NanasmaduServiceProvider`, and `JambubijiServiceProvider` before
   `SirsakratuServiceProvider` (`tests/common/mod.rs:9-19`).
3. Create a `ContactKind::Supplier` contact through Salakbali.
4. Create an item with a base unit and a ledger key through Nanasmadu.
5. Create a draft order with `NewPurchaseOrder::new(key, supplier_id, outlet_key, currency)` and
   one `NewPurchaseOrderLine` per item.
6. Call `order(po_id)`.
7. Call `receive(NewReceipt::new(key, po_id, outlet_key, lines))` for each delivery.
8. Create a bill with `NewBill::new(key, supplier_id, amount, currency, due_at)` and pay it with
   `pay_bill(bill_id, amount, reference)`.

```rust,no_run
use laravel::time::Timestamp;
use nanasmadu_laravel::{Catalog, NewItem};
use salakbali_laravel::{ContactKind, Contacts, NewContact};
use sirsakratu_laravel::{
    NewBill, NewPurchaseOrder, NewPurchaseOrderLine, NewReceipt, NewReceiptLine, Procurement,
};

async fn run() -> laravel::Result<()> {
    let supplier = Contacts::new()
        .create(NewContact::new(ContactKind::Supplier, "Kopi Nusantara"))
        .await?;
    let item = Catalog::new()
        .create_item(NewItem::ingredient("arabica", "Arabica", "g", "stock:arabica"))
        .await?;

    let procurement = Procurement::new();
    let order = procurement
        .create_po(
            NewPurchaseOrder::new("po-1", supplier.id, "store:pusat", "IDR")
                .line(NewPurchaseOrderLine::new(item.id, 10, "kg", 120_000)),
        )
        .await?;
    let order = procurement.order(order.id).await?;
    let line_id = procurement.po_lines(order.id).await?[0].id;

    let receipt = procurement
        .receive(NewReceipt::new(
            "grn-1",
            order.id,
            "store:pusat",
            vec![NewReceiptLine::new(line_id, 10_000, "g", 10_000, 0, 120)],
        ))
        .await?;
    assert_eq!(
        receipt.purchase_order.status,
        sirsakratu_laravel::PurchaseOrderStatus::Received
    );

    let due: Timestamp = laravel::now().into();
    let bill = procurement
        .create_bill(NewBill::new("bill-1", supplier.id, 1_200_000, "IDR", due).po(order.id))
        .await?;
    procurement.pay_bill(bill.id, 1_200_000, Some("transfer-1")).await?;

    Ok(())
}
```

## 3. Non-negotiable rules

- Keys are trimmed, 1 to 150 bytes, and contain no whitespace
  (`src/support/normalize_key.rs:3-13`).
- Outlet keys are trimmed, 1 to 191 bytes, and contain no whitespace
  (`src/support/normalize_outlet.rs:3-13`).
- A currency is exactly three ASCII uppercase letters. Only the code is stored; the exponent is
  not (`src/support/normalize_currency.rs:5-12`).
- An ordered quantity is positive. A unit price is zero or positive. A bill or payment amount is
  positive (`src/support/positive.rs:3-9`, `src/support/cost.rs:3-9`,
  `src/support/amount.rs:3-9`).
- The supplier must be a `ContactKind::Supplier` contact
  (`src/services/procurement/mod.rs:38-50`).
- An accepted receipt line uses the item base unit and needs an item `ledger_key`
  (`src/services/procurement/receive.rs:136-144`).
- `accepted_quantity + rejected_quantity` may not exceed the base-unit remaining on the purchase
  order line (`src/services/procurement/receive.rs:96-117`).
- Only an `ordered` or `partial` purchase order can be received
  (`src/services/procurement/receive.rs:51-61`).
- A receipt key is idempotent. Repeating it returns the stored receipt and does not move stock
  again (`src/services/procurement/receive.rs:34-47`).
- A bill that names a purchase order must use the same supplier and currency
  (`src/services/procurement/create_bill.rs:20-33`).
- A payment may not exceed the remaining balance
  (`src/services/procurement/pay_bill.rs:45-52`).
- A bill can be voided only while `open` and unpaid
  (`src/services/procurement/void_bill.rs:18-41`).

## 4. Footguns

- **The delivered `quantity` is not cross-checked.** `receive` validates the unit but compares
  `accepted + rejected` with the remaining base quantity. It does not compare the delivered
  quantity with accepted and rejected (`src/services/procurement/receive.rs:119-133`).
- **A receipt replay ignores the new payload.** The same key returns the stored receipt even if
  the purchase order, outlet, or lines differ (`src/services/procurement/receive.rs:34-47`).
- **Rejected goods do not lower `received_quantity`.** They are stored on the receipt line and
  never posted. Only accepted quantity advances the line
  (`src/services/procurement/receive.rs:152-152`).
- **`ReceiptStatus` has only `Posted`.** There is no draft receipt to post later
  (`src/models/receipt.rs:6-24`).
- **`unit_cost` does not reach the ledger.** The movement carries quantity only
  (`src/services/procurement/receive.rs:120-144`).
- **A bill is not created by receiving.** The bill amount and due date are caller inputs
  (`src/services/procurement/create_bill.rs:14-50`).
- **Duplicate pre-checks are unlocked.** A race can surface as `Database` from the unique index,
  not `DuplicateKey` (`src/services/procurement/create_po.rs:22-28`).
- **`pay_bill` is not idempotent.** A retry can pay twice. Guard with an application-level
  unique reference (`src/services/procurement/pay_bill.rs:17-77`).
- **An inactive supplier is accepted.** The lookup checks kind, not `Contact.active`
  (`src/services/procurement/mod.rs:38-50`).
- **A long reference is `InvalidKey`.** There is no reference-specific variant
  (`src/support/normalize_reference.rs:15-19`).
- **There are no events and no typed IDs.** Poll the rows and store raw `i64` IDs
  (`src/lib.rs:20-33`).
- **`create_po` reads the supplier before the empty-line check.** A bad supplier masks
  `EmptyPurchaseOrder` (`src/services/procurement/create_po.rs:16-20`).

## 5. Reference map

| Need | File |
| --- | --- |
| Exact models, inputs, methods, provider | [references/api.md](references/api.md) |
| Task recipes and a complete purchase | [references/recipes.md](references/recipes.md) |
| Error contract, pitfalls, retry matrix | [references/errors-and-pitfalls.md](references/errors-and-pitfalls.md) |
| Write paths, locks, schema | [references/internals.md](references/internals.md) |
| Versions, features, database, drift | [references/compatibility.md](references/compatibility.md) |
| Coverage ledger, evidence, probes, decisions | [references/evidence.md](references/evidence.md) |

Package docs:

- [Introduction](../../../docs/introduction.md)
- [Installation](../../../docs/installation.md)
- [Usage](../../../docs/usage.md)
- [Architecture](../../../docs/architecture.md)
- [Errors](../../../docs/errors.md)
- [Compatibility](../../../docs/compatibility.md)

## 6. Verification

Run from the package root:

```sh
cargo test -p sirsakratu-laravel --all-targets --features sqlite
cargo test -p sirsakratu-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Observed at `6b120a6` on 2026-12-14: 16 procurement tests and 1 doctest pass. The test harness
uses SQLite in memory unless `TEST_DATABASE_URL` is set
(`tests/common/mod.rs:21-34`).

Before claiming a consumer integration works, assert four values: the created order is `draft`
with `ordered_at == None`, `order` moves it to `ordered`, a receipt writes a `movement_id` and
raises the status to `partial` or `received`, and a full payment raises the bill to `paid`.
