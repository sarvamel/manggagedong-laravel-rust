# manggagedong-laravel-rust

Package Laravel for Rust untuk batch dapur, fulfillment, dan waste pada backend kafe `kedondongmasam`.

- Crate: `manggagedong-laravel`
- Provider: `ManggaGedongServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Test

```sh
cargo test -p manggagedong-laravel --all-targets --features sqlite
cargo clippy -p manggagedong-laravel --all-targets --features sqlite -- -D warnings
```
