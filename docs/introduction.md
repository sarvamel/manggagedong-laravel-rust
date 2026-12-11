# manggagedong-laravel

`manggagedong-laravel` menyediakan kitchen prep batches, fulfillments, and waste untuk aplikasi Laravel for Rust.

Provider `ManggaGedongServiceProvider` mendaftarkan migrasi package. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use manggagedong_laravel::ManggaGedongServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(ManggaGedongServiceProvider);
    })
    .create();
```
