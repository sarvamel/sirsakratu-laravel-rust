# Installation

This page installs `sirsakratu-laravel` `0.1.1` in a Laravel for Rust `0.3.0` application and
proves the integration with a migration and a test run.

## Requirements

| Requirement | Value |
| --- | --- |
| Rust | 1.99 or newer, edition 2024 |
| Framework | `laravel-rust` 0.3.0 |
| Package | `sirsakratu-laravel` 0.1.1 |
| Database | SQLite, PostgreSQL, or MySQL |
| Peer packages | `salakbali-laravel` 0.1.0, `nanasmadu-laravel` 0.1.0, `sawomatang-laravel` 0.1.0, `dukupalembang-laravel` 0.1.0, `jambubiji-laravel` 0.1.0 |

The manifest declares `edition = "2024"` and `rust-version = "1.99"`
([`Cargo.toml:1-5`](../Cargo.toml#L1-L5)). CI also runs a dedicated MSRV job on Rust 1.99.0
([`.github/workflows/ci.yml:137-153`](../.github/workflows/ci.yml#L137-L153)).

## Dependencies

```toml
[dependencies]
sirsakratu-laravel = "0.1"
laravel-rust = { version = "0.3.0", features = ["database-postgres"] }
```

`sirsakratu-laravel` declares its five peer packages as direct dependencies
([`Cargo.toml:45-49`](../Cargo.toml#L45-L49)):

| Package | Role |
| --- | --- |
| `salakbali-laravel` | Supplier contacts read by `supplier` |
| `nanasmadu-laravel` | Items and base units read by `item` |
| `sawomatang-laravel` | Unit registry used for base-unit conversion |
| `dukupalembang-laravel` | Currency validator behind `InvalidCurrency` |
| `jambubiji-laravel` | Stock ledger that receives accepted quantities |

Declare the owner packages directly when the application creates suppliers, items, or ledger
accounts. Do not create their rows through this package; it only reads them.

`laravel-rust` supplies the database driver. The package declares `sqlite`, `postgres`, and
`mysql` features only so it can build on its own
([`Cargo.toml:53-56`](../Cargo.toml#L53-L56)). Use one driver feature in the application.

## Providers

Register the owner providers before `SirsakratuServiceProvider`.

```rust
use jambubiji_laravel::JambubijiServiceProvider;
use laravel::Application;
use nanasmadu_laravel::NanasmaduServiceProvider;
use salakbali_laravel::SalakbaliServiceProvider;
use sawomatang_laravel::SawomatangServiceProvider;
use sirsakratu_laravel::SirsakratuServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SawomatangServiceProvider);
        providers.add(SalakbaliServiceProvider);
        providers.add(NanasmaduServiceProvider);
        providers.add(JambubijiServiceProvider);
        providers.add(SirsakratuServiceProvider);
    })
    .create();
```

The order matches the test harness at
[`tests/common/mod.rs:9-19`](../tests/common/mod.rs#L9-L19). `receive` performs real lookups and
writes:

```rust
let item = Catalog::new()
    .find_item_by_id(ItemId::new(item_id))
    .await?
    .ok_or(SirsakError::ItemNotFound(item_id))?;

let applied = Ledger::new()
    .apply(
        ApplyStock::new(ledger_item, location(&receipt.outlet_key), accepted, "receive")
            .reference(format!("po:{}", order.key))
            .idempotency_key(format!("sirsakratu:receipt:{}:line:{}", receipt.key, line.id)),
    )
    .await?;
```

Source: [`src/services/procurement/receive.rs:106-144`](../src/services/procurement/receive.rs#L106-L144).
If an owner provider is missing, the lookup or the ledger write fails at runtime.

## Migrations

`SirsakratuServiceProvider::register` adds the embedded migration directory and calls
`discover` ([`src/provider.rs:4-14`](../src/provider.rs#L4-L14)). Run the application migration
command after the provider is registered. The playground in this repository runs its own binary:

```sh
cargo run -p playground -- migrate
```

Source: [`justfile:53-54`](../justfile#L53-L54). The `laravel-rust` console kernel provides the
`migrate` command; the application chooses how it is invoked.

The migration creates six tables
([`database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:1-113`](../database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs#L1-L113)):

| Table | Purpose |
| --- | --- |
| `sirsakratu_purchase_orders` | Order header, supplier, outlet, currency, status, dates |
| `sirsakratu_po_lines` | Ordered item, quantity, unit, price, line total, received quantity |
| `sirsakratu_receipts` | Posted delivery header |
| `sirsakratu_receipt_lines` | Accepted and rejected quantities, cost, ledger movement |
| `sirsakratu_bills` | Supplier invoice header, optional purchase order, amount, due date |
| `sirsakratu_bill_payments` | Payment amount, paid date, reference |

The package does not run migrations itself. The application owns the migration command and the
database connection.

## Database configuration

The application chooses the connection. The test harness uses `DB_CONNECTION` and
`DATABASE_URL` and falls back to SQLite in memory
([`tests/common/mod.rs:21-34`](../tests/common/mod.rs#L21-L34)):

| Variable | Example | Meaning |
| --- | --- | --- |
| `DB_CONNECTION` | `postgres` | Driver name |
| `DATABASE_URL` | `postgres://user:pass@host/db` | Connection string |

The schema uses the framework schema builder. CI runs the same suite on SQLite, PostgreSQL 18,
and MySQL 8.4 ([`.github/workflows/ci.yml:20-120`](../.github/workflows/ci.yml#L20-L120)).

## Verify the installation

Run the package suite against SQLite:

```sh
cargo test -p sirsakratu-laravel --all-targets --features sqlite
cargo test -p sirsakratu-laravel --doc --features sqlite
```

Observed at `6b120a6` on 2026-12-14: 16 procurement tests and 1 doctest pass.

For a smaller proof in the application, create a purchase order and assert the draft row and the
computed line total:

```rust
use sirsakratu_laravel::{NewPurchaseOrder, NewPurchaseOrderLine, Procurement};

let order = Procurement::new()
    .create_po(
        NewPurchaseOrder::new("po-1", supplier_id, "store:pusat", "IDR")
            .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 120_000)),
    )
    .await?;

assert_eq!(order.status, sirsakratu_laravel::PurchaseOrderStatus::Draft);
assert_eq!(order.ordered_at, None);

let lines = Procurement::new().po_lines(order.id).await?;
assert_eq!(lines[0].line_total, 1_200_000);
```

## Checklist

- [ ] The application pins `laravel-rust` 0.3.0 and one driver feature.
- [ ] The five owner packages are available at runtime.
- [ ] `SawomatangServiceProvider`, `SalakbaliServiceProvider`, `NanasmaduServiceProvider`, and
      `JambubijiServiceProvider` are registered before `SirsakratuServiceProvider`.
- [ ] The application migration command includes the package migration directory.
- [ ] The six tables exist in the target database.
- [ ] At least one `ContactKind::Supplier` contact and one item with a base unit exist.
- [ ] The package tests pass against the chosen driver.

## If it fails

| Symptom | Cause | Fix |
| --- | --- | --- |
| `ContactNotFound` on `create_po` | No contact has the ID, or the Salakbali provider is missing | Create the contact; register Salakbali first |
| `NotSupplier` on `create_po` | The contact exists but is a customer | Use a `ContactKind::Supplier` contact |
| `ItemNotFound` on `create_po` | No item has the ID, or the Nanasmadu provider is missing | Create the item; register Nanasmadu first |
| `InvalidQuantity` on `create_po` | The ordered quantity is zero or negative | Use a positive quantity |
| `Unit` on `create_po` or `receive` | A unit does not convert to the item base unit | Use a unit known to Sawomatang |
| `InvalidCurrency` on `create_po` | The code is not three ASCII uppercase letters | Use a code such as `IDR` or `USD` |
| `MissingLedgerKey` on `receive` | The accepted item has no `ledger_key` | Give the item a ledger key before receiving |
| `Table not found` during `create_po` | Migrations did not run | Run the application migration command |
| `Ledger` on `receive` | A ledger write failed | Check the Jambubiji tables, the item ledger key, and the connection |
| `Database` on any call | A database read or write failed | Check the connection and the migrations |

## Next

Continue with [usage.md](usage.md#create-a-purchase-order) for a complete purchase.

## Sources

- `Cargo.toml:1-66`
- `src/provider.rs:4-14`
- `src/services/procurement/receive.rs:17-195`
- `database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:1-113`
- `tests/common/mod.rs:1-40`
- `.github/workflows/ci.yml:20-164`
- `justfile:53-54`
