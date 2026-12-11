# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.0 - 2026-12-11

### Added

- Purchase orders in `sirsak_purchase_orders` and lines in `sirsak_po_lines`.
- Receipts in `sirsak_receipts` and lines in `sirsak_receipt_lines`.
- Bills in `sirsak_bills` and payments in `sirsak_bill_payments`.
- `Procurement::create_po`, `order`, `receive`, `create_bill`, and `pay_bill`.
- Base-unit conversion through `sawomatang` and `receive` movements through
  `jambubiji`.
- Over-receive rejection, rejected goods kept out of stock, idempotent receipts, and
  partial bill payments.
