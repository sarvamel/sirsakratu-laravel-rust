# sirsakratu-laravel

`sirsakratu-laravel` menyediakan purchase order, penerimaan barang, tagihan supplier,
dan pembayaran untuk aplikasi Laravel for Rust. Package ini mengonversi satuan lewat
`sawomatang` dan menulis stok diterima lewat `jambubiji`.

Provider `SirsakratuServiceProvider` mendaftarkan migrasi package. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use sirsakratu_laravel::SirsakratuServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SirsakratuServiceProvider);
    })
    .create();
```

`Procurement` adalah service tanpa state:

```rust
use sirsakratu_laravel::{NewPurchaseOrder, NewPurchaseOrderLine, Procurement};

let procurement = Procurement::new();
let order = procurement
    .create_po(
        NewPurchaseOrder::new("po-1", supplier_id, "store:pusat", "IDR")
            .line(NewPurchaseOrderLine::new(item_id, 10, "kg", 120_000)),
    )
    .await?;
```
