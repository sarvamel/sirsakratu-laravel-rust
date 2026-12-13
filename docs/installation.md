# Instalasi

Crate tersedia di crates.io:

```toml
[dependencies]
sirsakratu-laravel = "0.1"
```

Daftarkan provider di aplikasi:

```rust
use laravel::Application;
use sirsakratu_laravel::SirsakratuServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(SirsakratuServiceProvider);
    })
    .create();
```

Jalankan migrasi aplikasi:

```sh
laravel migrate
```

Provider mendaftarkan direktori migrasi package. Package tidak memilih driver database;
aplikasi mengaktifkan driver pada dependency `laravel-rust` miliknya, misalnya
`database-postgres` atau `database-sqlite`.
