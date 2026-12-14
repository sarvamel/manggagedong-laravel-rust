# Installation

## Requirements

| Item | Version | Source |
| --- | --- | --- |
| Rust | 1.99 or newer | `Cargo.toml:5` |
| Edition | 2024 | `Cargo.toml:4` |
| `laravel-rust` | 0.3.0 with `database` | `Cargo.toml:42` |
| Database | SQLite, PostgreSQL, or MySQL | `Cargo.toml:52-55` |

## Dependencies

```toml
[dependencies]
manggagedong-laravel = "0.1"
pisangambon-laravel = "0.1"
jambubiji-laravel = "0.1"
nanasmadu-laravel = "0.1"
sawomatang-laravel = "0.1"
laravel-rust = { version = "0.3.0", features = ["database-sqlite"] }
```

Choose one driver feature on your own `laravel-rust` dependency: `database-sqlite`,
`database-postgres`, or `database-mysql`. The package features `sqlite`, `postgres`, and
`mysql` exist only so the crate can build and test on its own
([`Cargo.toml:50-58`](../Cargo.toml#L50-L58)).

`sawomatang-laravel` is needed because Pisangambon resolves units through its standard registry.
This package does not import it directly; the test harness registers its provider
([`tests/common/mod.rs:6`](../tests/common/mod.rs#L6)).

## Providers

Register all five providers. Order matters: the kitchen provider resolves items and recipes at
call time, and the ledger provider must register its tables before the kitchen tables are used.

```rust
use laravel::Application;
use jambubiji_laravel::JambubijiServiceProvider;
use manggagedong_laravel::ManggagedongServiceProvider;
use nanasmadu_laravel::NanasmaduServiceProvider;
use pisangambon_laravel::PisangambonServiceProvider;
use sawomatang_laravel::SawomatangServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SawomatangServiceProvider);
        providers.add(NanasmaduServiceProvider);
        providers.add(PisangambonServiceProvider);
        providers.add(JambubijiServiceProvider);
        providers.add(ManggagedongServiceProvider);
    })
    .create();
```

`ManggagedongServiceProvider` does two things: it adds `database/migrations` and calls
`discover` for the package
([`src/provider.rs:4-14`](../src/provider.rs#L4-L14)).

## Migrations

Run the application migrations after all providers are registered:

```sh
laravel migrate
```

The migration creates five tables in one function
([`database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs:4-91`](../database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs#L4-L91)):

| Table | Purpose |
| --- | --- |
| `manggagedong_batches` | Batch documents |
| `manggagedong_batch_movements` | Movements written by a completed batch |
| `manggagedong_fulfillments` | Fulfillment documents |
| `manggagedong_fulfillment_lines` | Movements written by a fulfillment |
| `manggagedong_waste` | Waste records |

Only `batch_movements` and `fulfillment_lines` have foreign keys, both to their parent package
table with `cascade_on_delete`. There are no foreign keys to `nanasmadu`, `pisangambon`, or
`jambubiji` tables.

## Database configuration

The package reads no configuration of its own. It uses the application's database connection.
In tests, the harness selects a driver from `TEST_DATABASE_URL` and defaults to in-memory
SQLite ([`tests/common/mod.rs:21-34`](../tests/common/mod.rs#L21-L34)).

For PostgreSQL and MySQL locally:

```sh
just test-pg
just test-mysql
```

Both start a Docker service, as defined in `docker-compose.yml` and the `justfile`
([`justfile:12-20`](../justfile#L12-L20)).

## Verify the installation

```sh
cargo test -p manggagedong-laravel --all-targets --features sqlite
```

At `0.1.2` this runs 9 kitchen tests and 2 integration tests. A fresh application can then
plan a batch against an active recipe whose output unit matches the output item's base unit and
whose output item has a `ledger_key`. See [Usage](usage.md) for the first call.

## Checklist

- Five providers registered, kitchen provider last.
- One `laravel-rust` database driver enabled.
- `laravel migrate` applied the five tables.
- The output item has a `ledger_key` and an active product record if it is stocked.
- The recipe output unit equals the output item's base unit.
