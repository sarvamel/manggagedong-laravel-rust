# manggagedong-laravel-rust

Package Laravel for Rust untuk batch dapur, fulfillment order, dan waste.

- Crate: `manggagedong-laravel`
- Provider: `ManggagedongServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0

## Tipe

- `PrepBatch`, `BatchStatus` (`Planned`, `InProgress`, `Completed`, `Cancelled`).
- `BatchMovement`, `BatchMovementKind` (`PrepIn`, `PrepOut`).
- `Fulfillment`, `FulfillmentStatus` (`Done`, `Reversed`).
- `FulfillmentLine`, `Waste`, `WasteReason` (`Expired`, `Damaged`, `Spillage`, `Test`).
- `NewBatch`, `FulfillOrderLine`, `NewWaste`, `BatchResult`.
- `Kitchen`, `ManggaError`.

## Aturan

- Batch bergerak `planned` → `in_progress` → `completed`; batch yang selesai atau
  dibatalkan tidak bisa dimulai, dan batch yang belum dimulai tidak bisa diselesaikan.
- `cancel` membatalkan batch `planned`; batch `in_progress` atau `completed` tidak
  bisa dibatalkan, dan membatalkan batch `cancelled` mengembalikan batch yang sama.
- `complete` berjalan dalam satu transaksi luar. Bahan keluar dengan movement
  `prep_out`; output batch masuk dengan `prep_in`.
- Output resep harus memakai satuan dasar item output dan item output wajib punya
  `ledger_key`, karena saldo stok hanya hidup di `jambubiji`.
- `fulfill` mengonsumsi resep untuk satu baris order dengan movement `sale`. Kunci
  fulfillment yang sama mengembalikan baris yang sudah ada tanpa memotong stok lagi.
- `reverse_fulfillment` mengembalikan bahan dengan movement `refund` dan menandai
  fulfillment `reversed`; pengulangan tidak mengembalikan dua kali.
- `record_waste` memotong stok dengan movement `waste`; kunci waste yang sama
  idempoten.
- Semua movement menyimpan `movement_id` `jambubiji` agar bisa diaudit. Package ini
  tidak menyimpan saldo stok.
- Referensi ke item, resep, dan outlet memakai ID atau key stabil; tidak ada foreign
  key ke tabel package lain.

## Test

```sh
cargo test -p manggagedong-laravel --all-targets --features sqlite
cargo clippy -p manggagedong-laravel --all-targets --features sqlite -- -D warnings
```

## Instalasi

Crate tersedia di crates.io:

```toml
[dependencies]
manggagedong-laravel = "0.1"
```

Daftarkan `ManggagedongServiceProvider`; lihat `docs/installation.md` untuk langkah lengkap.
