# sirsakratu-laravel-rust

Package Laravel for Rust untuk purchase order, penerimaan barang, tagihan supplier, dan
pembayaran.

- Crate: `sirsakratu-laravel`
- Provider: `SirsakratuServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0

## Tipe

- `PurchaseOrder`, `PurchaseOrderLine`, `PurchaseOrderStatus`.
- `Receipt`, `ReceiptLine`, `ReceiptStatus`.
- `Bill`, `BillPayment`, `BillStatus`.
- `NewPurchaseOrder`, `NewPurchaseOrderLine`, `NewReceipt`, `NewReceiptLine`, `NewBill`.
- `ReceiptResult`, `Procurement`, `SirsakError`.

## Aturan

- Purchase order dimulai `draft`; `order` memindahkannya ke `ordered` dan mengisi
  `ordered_at`. Memesan ulang PO yang sudah `ordered` mengembalikan PO yang sama.
- `cancel_po` membatalkan PO `draft` atau `ordered`. PO yang sudah `partial` atau
  `received` tidak bisa dibatalkan; membatalkan PO yang sudah `cancelled`
  mengembalikan PO yang sama.
- Hanya PO `ordered` atau `partial` yang bisa diterima.
- Kuantitas PO dikonversi ke satuan dasar item lewat `sawomatang` sebelum dibandingkan
  dengan `received_quantity`.
- `accepted_quantity + rejected_quantity` tidak boleh melebihi sisa kuantitas baris PO.
- Hanya `accepted_quantity` yang menulis movement `receive` ke `jambubiji`; barang
  ditolak tidak pernah masuk stok.
- Movement memakai item `ledger_key`, referensi `po:<key>`, dan idempotency
  `sirsakratu:receipt:<receipt_key>:line:<receipt_line_id>`.
- Status PO menjadi `partial` atau `received` dari total yang diterima; penerimaan yang
  seluruhnya ditolak membiarkan PO tetap `ordered`.
- `unit_cost` per satuan dasar disimpan di receipt line untuk COGS.
- Menerima dengan receipt key yang sama mengembalikan receipt yang sudah ada tanpa
  memindahkan stok lagi.
- Bill hanya bisa dibayar saat `open` atau `partial`; pembayaran tidak boleh melebihi
  sisa tagihan. Status menjadi `paid` saat lunas dan `partial` saat sebagian.
- `void_bill` membatalkan bill `open` yang belum punya pembayaran. Bill `partial`
  atau `paid` tidak bisa di-void karena pembayaran tidak dibalik otomatis.
- Bill yang menunjuk PO harus memakai supplier dan mata uang PO tersebut.

## Test

```sh
cargo test -p sirsakratu-laravel --all-targets --features sqlite
cargo clippy -p sirsakratu-laravel --all-targets --features sqlite -- -D warnings
```

## Instalasi

Crate tersedia di crates.io:

```toml
[dependencies]
sirsakratu-laravel = "0.1"
```

Daftarkan `SirsakratuServiceProvider`; lihat `docs/installation.md` untuk langkah lengkap.
