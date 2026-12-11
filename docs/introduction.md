# manggagedong-laravel

`manggagedong-laravel` menyediakan batch dapur, fulfillment order, dan waste untuk
aplikasi Laravel for Rust. Package ini memecah resep lewat `pisangambon` dan menulis
stok lewat `jambubiji`.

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

`Kitchen` adalah service tanpa state:

```rust
use manggagedong_laravel::{Kitchen, NewBatch};

let kitchen = Kitchen::new();
let batch = kitchen
    .plan(NewBatch::new("batch-1", recipe_id, 2_000, "kemang"))
    .await?;
```
