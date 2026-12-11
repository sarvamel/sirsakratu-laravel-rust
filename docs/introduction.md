# sirsakratu-laravel

`sirsakratu-laravel` menyediakan purchase orders, receipts, bills, and payments untuk aplikasi Laravel for Rust.

Provider `SirsakRatuServiceProvider` mendaftarkan migrasi package. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use sirsakratu_laravel::SirsakRatuServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SirsakRatuServiceProvider);
    })
    .create();
```
