# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.8 - 2026-12-15

### Changed

- Bump crate and internal dependency versions for release consistency.

## 0.1.0 - 2026-12-11

### Added

- Purchase orders in `sirsakratu_purchase_orders` and lines in `sirsakratu_po_lines`.
- Receipts in `sirsakratu_receipts` and lines in `sirsakratu_receipt_lines`.
- Bills in `sirsakratu_bills` and payments in `sirsakratu_bill_payments`.
- `Procurement::create_po`, `order`, `receive`, `create_bill`, and `pay_bill`.
- Base-unit conversion through `sawomatang` and `receive` movements through
  `jambubiji`.
- Over-receive rejection, rejected goods kept out of stock, idempotent receipts, and
  partial bill payments.
