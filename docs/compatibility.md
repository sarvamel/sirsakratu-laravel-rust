# Compatibility

Version, feature, database, and drift reference for `sirsakratu-laravel` `0.1.8` at commit
`6b120a6`. No git tag exists, so the commit is the anchor.

## Supported versions

| Item | Value | Source |
| --- | --- | --- |
| Package | `0.1.8` | `Cargo.toml:1-5` |
| Rust | 1.99 or newer | `Cargo.toml:1-5` |
| Edition | 2024 | `Cargo.toml:1-5` |
| Framework | `laravel-rust` 0.3.0 | `Cargo.toml:42-42` |

Only `0.1.8` was analyzed. No claim is made for `0.1.0`.

## Features

| Feature | Forwards to | Use |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | SQLite and docs.rs |
| `postgres` | `laravel-rust/database-postgres` | PostgreSQL |
| `mysql` | `laravel-rust/database-mysql` | MySQL |

Source: `Cargo.toml:51-56`. The package builds against `laravel-rust` with
`default-features = false, features = ["database"]` (`Cargo.toml:42-42`) and adds a driver only
through a feature. Enable one driver in the application.

## Peer dependencies

| Dependency | Version | Role |
| --- | --- | --- |
| `salakbali-laravel` | 0.1.8 | Supplier contacts |
| `nanasmadu-laravel` | 0.1.8 | Items and base units |
| `sawomatang-laravel` | 0.1.8 | Unit registry and conversion |
| `dukupalembang-laravel` | 0.1.8 | Currency validation |
| `jambubiji-laravel` | 0.1.8 | Stock ledger |
| `serde` | 1 | Model derives |
| `thiserror` | 2 | Error derive |

Resolved versions in `Cargo.lock`:

| Crate | Version | Lock lines |
| --- | --- | --- |
| `laravel-rust` | 0.3.0 | `Cargo.lock:1705-1708` |
| `salakbali-laravel` | 0.1.8 | `Cargo.lock:3138-3141` |
| `nanasmadu-laravel` | 0.1.8 | `Cargo.lock:2562-2565` |
| `sawomatang-laravel` | 0.1.8 | `Cargo.lock:3164-3167` |
| `dukupalembang-laravel` | 0.1.8 | `Cargo.lock:807-810` |
| `jambubiji-laravel` | 0.1.8 | `Cargo.lock:1520-1523` |
| `serde` | 1.0.230 | `Cargo.lock:3216-3219` |
| `thiserror` | 2.0.21 | `Cargo.lock:3560-3563` |

The package talks to the owner packages only through their public services and model fields. It
stores owner IDs as plain integers and creates no cross-package foreign key.

## Database

| Database | CI image or setting | Lock behavior |
| --- | --- | --- |
| SQLite | `sqlite::memory:` in the test job | Writers serialize; `FOR UPDATE` is not a row lock |
| PostgreSQL | `postgres:18-alpine` | `FOR UPDATE` takes the row lock |
| MySQL | `mysql:8.4` | `FOR UPDATE` takes the row lock |

CI runs the same suite on all three
(`.github/workflows/ci.yml:20-120`). Local probes in this pass used SQLite only; PostgreSQL and
MySQL were not run on this machine.

## CI matrix

| Job | Runs |
| --- | --- |
| `Test (SQLite)` | fmt, clippy, tests, doctests, all-features check, docs, publish dry run |
| `Test (PostgreSQL)` | tests and doctests against PostgreSQL 18 |
| `Test (MySQL)` | tests and doctests against MySQL 8.4 |
| `Playground smoke test` | `cargo test -p playground` |
| `MSRV (1.99)` | `cargo check` on Rust 1.99.0, with and without `postgres` |
| `Package` | `cargo package --list` |

Source: `.github/workflows/ci.yml:20-164`. The SQLite steps are
`.github/workflows/ci.yml:34-53`; the MSRV steps are `.github/workflows/ci.yml:137-153`.

## Sibling API surface used

| Call | Owner | Call site |
| --- | --- | --- |
| `Contacts::new()` | `salakbali-laravel` | `src/services/procurement/mod.rs:38-50` |
| `Contacts::find_by_id(ContactId)` | `salakbali-laravel` | `src/services/procurement/mod.rs:38-50` |
| `ContactKind::Supplier` | `salakbali-laravel` | `src/services/procurement/mod.rs:45-47` |
| `Catalog::new()` | `nanasmadu-laravel` | `src/services/procurement/mod.rs:30-36` |
| `Catalog::find_item_by_id(ItemId)` | `nanasmadu-laravel` | `src/services/procurement/mod.rs:30-36` |
| `Item.base_unit` | `nanasmadu-laravel` | `src/services/procurement/mod.rs:81-81` |
| `Item.ledger_key` | `nanasmadu-laravel` | `src/services/procurement/receive.rs:137-137` |
| `UnitRegistry::standard()` | `sawomatang-laravel` | `src/services/procurement/mod.rs:82-83` |
| `Quantity::new(...).convert_to(...)` | `sawomatang-laravel` | `src/services/procurement/mod.rs:83-83` |
| `Rounding::HalfUp` | `sawomatang-laravel` | `src/services/procurement/mod.rs:83-83` |
| `Currency::new(code, 0)` | `dukupalembang-laravel` | `src/support/normalize_currency.rs:6-6` |
| `Currency::code()` | `dukupalembang-laravel` | `src/support/normalize_currency.rs:11-11` |
| `Ledger::new().apply(ApplyStock)` | `jambubiji-laravel` | `src/services/procurement/receive.rs:138-143` |

The supplier lookup returns `Option`; the package maps `None` to `ContactNotFound`. It does not
filter by `Contact.active`. The item lookup returns `Option`; the package maps `None` to
`ItemNotFound`.

## Version notes

`CHANGELOG.md` records `0.1.8` and `0.1.0`; it has no `0.1.1` entry (`CHANGELOG.md:7-18`). The
crate is `0.1.8`. The `0.1.1` release commit `029f931` changed only `Cargo.toml`; `812839e`
updated `Cargo.lock` (`git show --stat 029f931`, `git show --stat 812839e`).

Changes after the `0.1.0` changelog entry, from `git log --oneline`:

| Commit | Change | Documented here |
| --- | --- | --- |
| `a97c55d` | Add purchase order cancellation and bill voiding | Yes |
| `764bfe5` | Drop the unreachable receipt draft status | Yes |
| `4260ebf` | Read suppliers and items through the owner lookups | Yes |
| `4cd5ba1` | Document registry installation | Install section |
| `fc52846` | Depend on published crates instead of local paths | Install section |
| `535ff05` | Rename the provider to one PascalCase word | `SirsakratuServiceProvider` |

Two commits do not change the crate API: `41bfb49` (database prefixes) and `0a908b8` (initial
procurement tables and receipts). The merge commits are not listed.

## Drift

| ID | Observation | Effect | Anchor |
| --- | --- | --- | --- |
| D-001 | `ReceiptStatus` has only `Posted` | There is no draft or reversed receipt state | `src/models/receipt.rs:6-24` |
| D-002 | The delivered `quantity` and `unit` are converted but not compared to accepted and rejected | A payload can disagree with its own accepted and rejected values | `src/services/procurement/receive.rs:119-133` |
| D-003 | A receipt replay ignores the new payload | The stored receipt is returned for a different input with the same key | `src/services/procurement/receive.rs:34-47` |
| D-004 | The supplier lookup ignores `Contact.active` | An inactive supplier can be used | `src/services/procurement/mod.rs:38-50` |
| D-005 | Duplicate pre-checks run without a lock | A race surfaces as `Database`, not `DuplicateKey` | `src/services/procurement/create_po.rs:22-28` |
| D-006 | `create_bill` is not transactional and reads the purchase order before the insert | A concurrent change can pass the check | `src/services/procurement/create_bill.rs:20-50` |
| D-007 | `unit_cost` is stored on the receipt line but not sent to the ledger | Stock valuation is external | `src/services/procurement/receive.rs:120-144` |
| D-008 | A bill is independent of the purchase order amount and received value | The caller decides the bill total | `src/services/procurement/create_bill.rs:14-50` |
| D-009 | There is no receipt, bill, or payment reversal | A paid bill and a posted receipt are final | `src/services/procurement/void_bill.rs:14-53` |
| D-010 | A reference longer than 255 bytes returns `InvalidKey` | The variant names a key, not a reference | `src/support/normalize_reference.rs:15-19` |
| D-011 | The currency exponent is discarded | Only the three-letter code is stored | `src/support/normalize_currency.rs:5-12` |
| D-012 | `CHANGELOG.md` has no `0.1.1` entry | Do not infer `0.1.1` changes from it | `CHANGELOG.md:7-18` |
| D-013 | `build.rs` watches `tests/database/migrations` | The path is absent; the watch is a no-op | `build.rs:1-7` |
| D-014 | There are no events and no typed-ID integration surface | Consumers poll and store raw `i64` IDs | `src/lib.rs:20-33` |
| D-015 | `create_po` checks the supplier before the empty-line check | A bad supplier masks `EmptyPurchaseOrder` | `src/services/procurement/create_po.rs:16-20` |

These are behavior notes at `6b120a6`. They are not part of a documentation change. Re-check them
after a version bump.

## Upgrade checklist

- [ ] Pin `laravel-rust` 0.3.0 and one driver feature.
- [ ] Pin `salakbali-laravel`, `nanasmadu-laravel`, `sawomatang-laravel`,
      `dukupalembang-laravel`, and `jambubiji-laravel` at 0.1.
- [ ] Register `SawomatangServiceProvider`, `SalakbaliServiceProvider`,
      `NanasmaduServiceProvider`, and `JambubijiServiceProvider` before
      `SirsakratuServiceProvider`.
- [ ] Run migrations and confirm the six tables.
- [ ] Create at least one supplier contact and one item with a base unit and ledger key.
- [ ] Add an idempotency guard around `pay_bill`.
- [ ] Treat a receipt replay as success and do not change its payload.
- [ ] Check a bill's due date and amount in the application.
- [ ] Enforce supplier active state in the application if it matters.
- [ ] Run the suite for the chosen driver.

## Sources

- `Cargo.toml:1-66`, `Cargo.lock:807-810`, `Cargo.lock:1520-1523`,
  `Cargo.lock:1705-1708`, `Cargo.lock:2562-2565`, `Cargo.lock:3138-3141`,
  `Cargo.lock:3164-3167`, `Cargo.lock:3216-3219`, `Cargo.lock:3560-3563`
- `.github/workflows/ci.yml:1-164`
- `CHANGELOG.md:1-18`
- `src/services/procurement/mod.rs:30-86`, `src/services/procurement/receive.rs:34-150`,
  `src/services/procurement/create_bill.rs:14-50`,
  `src/services/procurement/void_bill.rs:14-53`
- `src/support/normalize_currency.rs:5-12`,
  `src/support/normalize_reference.rs:5-22`
- `git log --oneline`, `git show --stat 029f931`, `git show --stat 812839e`
