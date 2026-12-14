# Evidence

This file records what the documentation for `sirsakratu-laravel` `0.1.1` covers, the source
anchor behind each material claim, the probes that were run, and the decisions taken while
writing. Package commit `6b120a6`, no git tag, analyzed `2026-12-14`.

## 1. Coverage ledger

| Deliverable | Lines | Covers | Primary sources |
| --- | --- | --- | --- |
| `README.md` | 288 | Scope, install, quick start, receive flow, bills, lifecycle, rules, API, errors, drift, tests | `src/lib.rs`, `src/provider.rs`, `src/services/procurement/*`, migration, `tests/*` |
| `docs/introduction.md` | 133 | Model, boundaries, money and quantity rules, purchase flow, reading path | `src/services/procurement/mod.rs`, `src/models/*`, `src/support/*` |
| `docs/installation.md` | 199 | Requirements, dependencies, providers, migrations, connection, verification | `Cargo.toml`, `src/provider.rs`, `tests/common/mod.rs`, CI |
| `docs/usage.md` | 353 | Every operation, partial delivery, replay, rejected goods, a complete purchase | `src/services/procurement/*`, `src/support/types/*`, `tests/procurement.rs` |
| `docs/architecture.md` | 249 | Crate map, six tables, write paths, locks, error boundary, build | models, migration, `src/error.rs`, service paths |
| `docs/errors.md` | 182 | 25 variants, nested errors, retry matrix, common mistakes | `src/error.rs`, `src/support/*`, service paths |
| `docs/compatibility.md` | 176 | Versions, features, database support, CI, sibling APIs, drift D-001 to D-015 | `Cargo.toml`, `Cargo.lock`, CI, `CHANGELOG.md`, git log |
| `.opencode/skills/sirsakratu-laravel/SKILL.md` | 183 | Agent scope, fast path, rules, footguns, file map, verification | All of the above |
| `references/api.md` | 317 | Models, inputs, methods, provider, missing integration surface | `src/models/*`, `src/support/types/*`, `src/services/procurement/*` |
| `references/recipes.md` | 361 | 22 task recipes from create to recovery | Service paths, `tests/procurement.rs` |
| `references/errors-and-pitfalls.md` | 233 | Contract, recovery, retry, P-001 to P-017 | `src/error.rs`, `src/support/*`, service paths |
| `references/internals.md` | 260 | Module layout, schema, transaction bodies, locks, boundaries | `src/*`, migration, `tests/*` |
| `references/compatibility.md` | 168 | Versions, features, CI, sibling APIs, drift, upgrade list | `Cargo.toml`, `Cargo.lock`, CI, git log |
| `references/evidence.md` | this file | Coverage, anchors, drift, probes, decisions | This pass |

The package root has no AGENTS.md and no AGENT.md (`ls` returns "No such file or directory").
The package has no local rule file to read. Its `README.md`, `docs/`, and source were read
directly. This absence is recorded rather than filled; adding a rule file is not part of the
documentation task.

## 2. Evidence table

| ID | Claim | Anchor | Checked by |
| --- | --- | --- | --- |
| E-01 | Package version is `0.1.1`, edition 2024, MSRV 1.99 | `Cargo.toml:1-5` | `cat -n Cargo.toml` |
| E-02 | Dependencies are `laravel-rust` 0.3.0, `salakbali` 0.1.0, `nanasmadu` 0.1.0, `sawomatang` 0.1.0, `dukupalembang` 0.1.0, `jambubiji` 0.1.0, `serde` 1, `thiserror` 2 | `Cargo.toml:41-49` | `cat -n Cargo.toml` |
| E-03 | Driver features `sqlite`, `postgres`, `mysql` only forward to `laravel-rust` | `Cargo.toml:51-56` | `cat -n Cargo.toml` |
| E-04 | docs.rs builds with the `sqlite` feature | `Cargo.toml:58-59` | `cat -n Cargo.toml` |
| E-05 | Provider adds migrations and calls `discover` | `src/provider.rs:4-14` | `cat -n` |
| E-06 | Migration creates six tables | `database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:1-113` | `cat -n` |
| E-07 | Purchase order `key` is varchar(191) and unique | migration `:5-20` | `cat -n` |
| E-08 | Purchase order `supplier_contact_id` has no foreign key | migration `:5-20` | `cat -n` |
| E-09 | PO lines cascade on delete and index `po_id` and `item_id` | migration `:22-40` | `cat -n` |
| E-10 | Receipt `key` is unique and `po_id` cascades | migration `:42-58` | `cat -n` |
| E-11 | Receipt lines index `receipt_id` and `po_line_id`; `po_line_id` has no foreign key | migration `:60-80` | `cat -n` |
| E-12 | Bill `po_id` is nullable and has no foreign key | migration `:82-97` | `cat -n` |
| E-13 | Bill payments index `bill_id` and store a nullable reference | migration `:99-113` | `cat -n` |
| E-14 | Keys are trimmed, 1 to 150 bytes, no whitespace | `src/support/normalize_key.rs:3-13` | `cat -n` |
| E-15 | Outlet keys are trimmed, 1 to 191 bytes, no whitespace | `src/support/normalize_outlet.rs:3-13` | `cat -n` |
| E-16 | Currency is validated by `Currency::new(trim, 0)` and only the code is stored | `src/support/normalize_currency.rs:5-12` | `cat -n` |
| E-17 | A reference is trimmed, empty becomes `None`, over 255 bytes returns `InvalidKey` | `src/support/normalize_reference.rs:5-22` | `cat -n` |
| E-18 | Ordered quantity is positive; unit price is zero or positive; bill and payment amount is positive | `src/support/positive.rs:3-9`, `src/support/cost.rs:3-9`, `src/support/amount.rs:3-9` | `cat -n` |
| E-19 | Accepted and rejected quantity is zero or positive | `src/support/non_negative.rs:3-9` | `cat -n` |
| E-20 | `create_po` normalizes, loads the supplier, checks lines, checks the duplicate key, then inserts in one transaction | `src/services/procurement/create_po.rs:10-79` | `cat -n` |
| E-21 | The supplier loader maps `None` to `ContactNotFound` and checks `ContactKind::Supplier` only | `src/services/procurement/mod.rs:38-50` | `cat -n` |
| E-22 | The item loader maps `None` to `ItemNotFound` | `src/services/procurement/mod.rs:30-36` | `cat -n` |
| E-23 | Base-unit conversion uses `UnitRegistry::standard` and `Rounding::HalfUp` | `src/services/procurement/mod.rs:78-86` | `cat -n` |
| E-24 | `order` locks the order, treats `Ordered` as a no-op, and rejects later states | `src/services/procurement/order.rs:10-44` | `cat -n` |
| E-25 | `cancel_po` locks the order, treats `Cancelled` as a no-op, and rejects partial or received | `src/services/procurement/cancel_po.rs:9-41` | `cat -n` |
| E-26 | `receive` looks up the key, locks the order, rejects a non-receivable status, inserts the receipt and lines, posts accepted stock, and recomputes the status | `src/services/procurement/receive.rs:11-195` | `cat -n` |
| E-27 | A receipt replay returns the stored receipt, its lines, and the current order | `src/services/procurement/receive.rs:34-47` | `cat -n` |
| E-28 | `accepted + rejected` may not exceed the base-unit remaining | `src/services/procurement/receive.rs:96-117` | `cat -n` |
| E-29 | The delivered quantity and unit are converted but not compared to accepted and rejected | `src/services/procurement/receive.rs:119-133` | `cat -n` |
| E-30 | An accepted line requires `item.ledger_key`; the movement uses reference `po:{key}` and an idempotency key | `src/services/procurement/receive.rs:136-150` | `cat -n` |
| E-31 | Only accepted quantity advances `received_quantity` | `src/services/procurement/receive.rs:152-152` | `cat -n` |
| E-32 | Status is `Ordered` at zero received, `Received` at full, else `Partial` | `src/services/procurement/receive.rs:156-184` | `cat -n` |
| E-33 | `create_bill` checks supplier and currency when a purchase order is named, then inserts without a transaction | `src/services/procurement/create_bill.rs:9-50` | `cat -n` |
| E-34 | `pay_bill` locks the bill, rejects an overpayment, inserts a payment, and sets partial or paid | `src/services/procurement/pay_bill.rs:12-77` | `cat -n` |
| E-35 | `void_bill` locks the bill and accepts only an open bill with no payments | `src/services/procurement/void_bill.rs:9-53` | `cat -n` |
| E-36 | Find methods read one row or list rows by `id` | `src/services/procurement/find.rs:6-51` | `cat -n` |
| E-37 | `unpack` restores `SirsakError`, `LedgerError`, or `SawoError`, else `Database` | `src/error.rs:146-159` | `cat -n` |
| E-38 | `SirsakError` has 25 variants | `src/error.rs:5-138` | `cat -n`, counted manually |
| E-39 | `ReceiptStatus` has one variant, `Posted` | `src/models/receipt.rs:6-24` | `cat -n` |
| E-40 | The test suite has 16 procurement tests and 1 doctest | `tests/procurement.rs`, `src/lib.rs:9` | `cargo test` output |
| E-41 | Test harness registers the owners before Sirsakratu | `tests/common/mod.rs:9-19` | `cat -n` |
| E-42 | Test harness uses SQLite memory unless `TEST_DATABASE_URL` is set | `tests/common/mod.rs:21-34` | `cat -n` |
| E-43 | CI runs SQLite, PostgreSQL 18, MySQL 8.4, playground, MSRV 1.99.0, package | `.github/workflows/ci.yml:20-164` | `cat -n` |
| E-44 | Changelog stops at `0.1.0` | `CHANGELOG.md:7-18` | `cat -n` |
| E-45 | No git tag exists | `git tag` | empty output |
| E-46 | Release commit `029f931` changes only `Cargo.toml`; `812839e` changes only `Cargo.lock` | `git show --stat 029f931`, `git show --stat 812839e` | 1 file each |
| E-47 | Locked versions match the manifest | `Cargo.lock:807-810`, `:1520-1523`, `:1705-1708`, `:2562-2565`, `:3138-3141`, `:3164-3167`, `:3216-3219`, `:3560-3563` | `sed -n` per entry |
| E-48 | `justfile` migrates through the playground binary | `justfile:53-54` | `cat -n` |
| E-49 | `build.rs` watches `tests/database/migrations`, which does not exist | `build.rs:1-7` | `cat -n`, `ls tests` |
| E-50 | No events, typed IDs, or consumer traits are exported | `src/lib.rs:20-33` | `cat -n` |

## 3. Drift table

| ID | Observation | Why it matters | Anchor | Status |
| --- | --- | --- | --- | --- |
| D-001 | `ReceiptStatus` has only `Posted` | A draft-then-post receipt flow cannot be built on this version | `src/models/receipt.rs:6-24` | Open at `6b120a6` |
| D-002 | The delivered `quantity` and `unit` are not compared to accepted and rejected | The payload can contradict its own accepted and rejected values | `src/services/procurement/receive.rs:119-133` | Open |
| D-003 | A receipt replay ignores the new payload | A different delivery under the same key silently returns the stored receipt | `src/services/procurement/receive.rs:34-47` | Open |
| D-004 | The supplier lookup ignores `Contact.active` | An inactive supplier can be used | `src/services/procurement/mod.rs:38-50` | Open |
| D-005 | Duplicate pre-checks run without a lock | A race surfaces as `Database`, not `DuplicateKey` | `src/services/procurement/create_po.rs:22-28` | Open |
| D-006 | `create_bill` is not transactional and reads the order before the insert | A concurrent change can pass the check | `src/services/procurement/create_bill.rs:20-50` | Open |
| D-007 | `unit_cost` is stored but not sent to the ledger | Stock valuation is external to the package | `src/services/procurement/receive.rs:120-144` | Open |
| D-008 | A bill is independent of the purchase order amount and received value | The caller decides the bill total | `src/services/procurement/create_bill.rs:14-50` | Open |
| D-009 | No receipt, bill, or payment reversal | A posted receipt and a paid bill are final | `src/services/procurement/void_bill.rs:14-53` | Open |
| D-010 | A reference over 255 bytes returns `InvalidKey` | The variant name misleads callers | `src/support/normalize_reference.rs:15-19` | Open |
| D-011 | The currency exponent is discarded | Only the three-letter code is stored | `src/support/normalize_currency.rs:5-12` | Open |
| D-012 | Changelog stops at `0.1.0` | The changelog under-reports `0.1.1` | `CHANGELOG.md:7-18` | Open |
| D-013 | `build.rs` watches an absent migration path | The second watch is a no-op | `build.rs:1-7` | Open |
| D-014 | No events and no typed-ID integration surface | Consumers poll and store raw `i64` IDs | `src/lib.rs:20-33` | Open |
| D-015 | `create_po` checks the supplier before the empty-line check | A bad supplier masks `EmptyPurchaseOrder` | `src/services/procurement/create_po.rs:16-20` | Open |

These are documented, not fixed. The task was documentation and a usage skill. Changing the
source, tests, or migration is out of scope and was not done.

## 4. Probe log

Working directory: `/root/project/sirsakratu-laravel-rust`, branch
`docs/package-readme-and-docs`, base commit `6b120a6`.

### Source and test probes

| Command | Result |
| --- | --- |
| `cargo test -p sirsakratu-laravel --all-targets --features sqlite` | Exit 0. 0 lib tests, 16 procurement tests passed |
| `cargo test -p sirsakratu-laravel --doc --features sqlite` | Exit 0. 1 doctest passed |
| `cargo fmt --all -- --check` | Exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0 |

PostgreSQL and MySQL were not run locally. No server was started, and `TEST_DATABASE_URL` was not
set. The compatibility page states that CI covers those drivers.

### Documentation probes

| Command | Result |
| --- | --- |
| `bash /tmp/opencode/sirsakratu-anchor-probe.sh` | Final run: no missing markdown links, no missing backtick file, no out-of-range anchor |
| `npx --yes markdownlint-cli2@0.23.2 --config /root/project/manifesting/.markdownlint-cli2.yaml --no-globs 'README.md' 'docs/*.md' '.opencode/skills/**/*.md'` | 14 files linted, 0 issues |
| `git status --short` | `README.md`, `docs/installation.md`, `docs/introduction.md` modified; `.opencode/`, `docs/architecture.md`, `docs/compatibility.md`, `docs/errors.md`, `docs/usage.md` untracked |

The anchor probe extracts every markdown link and every backticked path with an optional line
range. It resolves skill-relative `references/...` citations, checks that the file exists, and
checks the line range against the file length. The first run found:

- the not-yet-written `references/evidence.md`;
- a bare reference to `references/errors-and-pitfalls.md` in `references/api.md` that did not
  resolve from the repository root.

The link was changed to `references/errors-and-pitfalls.md`, and the probe was rerun after this
file was written.

The markdownlint command uses `--no-globs` so the manifesting config does not pull in generated
`target/doc` files. The linted set is exactly the 14 authored files.

### Consumer-facing checks named in the docs

The skill instructs the reader to assert four values after a first integration: the created order
is `draft` with `ordered_at == None`, `order` moves it to `ordered`, a receipt writes a
`movement_id` and raises the status to `partial` or `received`, and a full payment raises the
bill to `paid`. Those values appear in `tests/procurement.rs:77-141`, `:111-141`, `:188-207`, and
`:225-247`, and were confirmed by the passing suite.

## 5. Decision log

| Decision | Alternative rejected | Reason |
| --- | --- | --- |
| Write all deliverables in English | Keep the existing Indonesian pages and translate later | The task requires English docs and skill text |
| Put the skill at `.opencode/skills/sirsakratu-laravel/` | A repository-level skill folder | The skill travels with the package, next to the docs it cites |
| Keep six `docs/` pages plus a six-file skill reference set | One large reference file | The house style separates API, recipes, errors, internals, compatibility, and evidence |
| Record drift as D-001 to D-015 | Fix the source findings | Source, tests, migration, and manifests are out of scope for this task |
| State SQLite-only local probes | Claim all databases were tested | No PostgreSQL or MySQL server was run locally |
| Treat `CHANGELOG.md` as stale and cite git commits | Infer `0.1.1` changes from the changelog | The changelog ends at `0.1.0`; the release commit changes only `Cargo.toml` |
| Describe accepted and rejected quantity as authoritative | Describe the delivered quantity as checked against stock | The conversion result of `quantity` and `unit` is validated but discarded |
| Document `ReceiptStatus` as single-variant | Describe a draft and post lifecycle | The enum has one variant and the commit `764bfe5` removed the draft state |
| Document `unit_cost` as stored but not posted | Describe stock valuation | The ledger call carries quantity only |
| Document the bill as caller-supplied | Derive it from the purchase order | The package never computes a bill amount |
| Record the absence of AGENTS.md/AGENT.md | Create a rule file | The task is documentation, not package governance |
| Anchor every material claim to a file and line | Summarize from memory | The repository rules require evidence-anchored authoring |
| Use full paths in the skill source lists | Shorten repeated paths | Bare file names do not resolve from the repository root and fail the anchor probe |

## 6. Scope boundary

Touched files:

- `README.md` (rewritten)
- `docs/introduction.md` (rewritten)
- `docs/installation.md` (rewritten)
- `docs/usage.md` (new)
- `docs/architecture.md` (new)
- `docs/errors.md` (new)
- `docs/compatibility.md` (new)
- `.opencode/skills/sirsakratu-laravel/SKILL.md` (new)
- `.opencode/skills/sirsakratu-laravel/references/api.md` (new)
- `.opencode/skills/sirsakratu-laravel/references/recipes.md` (new)
- `.opencode/skills/sirsakratu-laravel/references/errors-and-pitfalls.md` (new)
- `.opencode/skills/sirsakratu-laravel/references/internals.md` (new)
- `.opencode/skills/sirsakratu-laravel/references/compatibility.md` (new)
- `.opencode/skills/sirsakratu-laravel/references/evidence.md` (new)

Not touched: `src/`, `tests/`, `database/`, `Cargo.toml`, `Cargo.lock`, `justfile`,
`.github/`, `playground/`, `CHANGELOG.md`, and any package gate.

No commit or push was made. The changes are left in the working tree on
`docs/package-readme-and-docs` for review.

## Sources

- `Cargo.toml:1-66`, `Cargo.lock` entries named above
- `src/lib.rs:1-33`, `src/provider.rs:1-15`, `src/error.rs:1-159`
- `src/models/*.rs`, `src/support/*.rs`, `src/support/types/*.rs`
- `src/services/procurement/*.rs`
- `database/migrations/2027_01_10_000600_sirsakratu_create_procurement_tables.rs:1-113`
- `tests/procurement.rs:1-443`, `tests/common/mod.rs:1-40`
- `.github/workflows/ci.yml:1-164`, `justfile:1-76`, `CHANGELOG.md:1-18`, `build.rs:1-7`
