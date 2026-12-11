# sirsakratu-laravel-rust

Package Laravel for Rust untuk purchase order, penerimaan, tagihan, dan pembayaran pada backend kafe `kedondongmasam`.

- Crate: `sirsakratu-laravel`
- Provider: `SirsakRatuServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Test

```sh
cargo test -p sirsakratu-laravel --all-targets --features sqlite
cargo clippy -p sirsakratu-laravel --all-targets --features sqlite -- -D warnings
```
