# manggagedong-laravel-rust

Package Laravel for Rust untuk batch dapur, fulfillment, dan waste.

- Crate: `manggagedong-laravel`
- Provider: `ManggaGedongServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0

## Test

```sh
cargo test -p manggagedong-laravel --all-targets --features sqlite
cargo clippy -p manggagedong-laravel --all-targets --features sqlite -- -D warnings
```
