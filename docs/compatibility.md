# Compatibility

## Supported

| Item | Range | Evidence |
| --- | --- | --- |
| Rust | `1.99` or newer | `Cargo.toml:5` |
| Edition | 2024 | `Cargo.toml:4` |
| `laravel-rust` | `0.3.0` with `database` | `Cargo.toml:42` |
| `pisangambon-laravel` | `0.1.0` (caret) | `Cargo.toml:45` |
| `sawomatang-laravel` | `0.1.0` (caret) | `Cargo.toml:46` |
| `nanasmadu-laravel` | `0.1.0` (caret) | `Cargo.toml:47` |
| `jambubiji-laravel` | `0.1.0` (caret) | `Cargo.toml:48` |
| SQLite | `sqlite` feature | `Cargo.toml:53`, `justfile:3-6` |
| PostgreSQL | `postgres` feature | `Cargo.toml:54`, `justfile:12-15` |
| MySQL | `mysql` feature | `Cargo.toml:55`, `justfile:17-20` |

The lockfile resolves every sibling at `0.1.0`:
`jambubiji-laravel` ([`Cargo.lock:1520-1522`](../Cargo.lock#L1520-L1522)),
`nanasmadu-laravel` ([`Cargo.lock:2576-2578`](../Cargo.lock#L2576-L2578)),
`pisangambon-laravel` ([`Cargo.lock:2741-2743`](../Cargo.lock#L2741-L2743)),
`sawomatang-laravel` ([`Cargo.lock:3180-3182`](../Cargo.lock#L3180-L3182)), and
`laravel-rust` ([`Cargo.lock:1705-1707`](../Cargo.lock#L1705-L1707)).

## Features

| Feature | Effect | When to enable |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | Local tests and docs.rs |
| `postgres` | `laravel-rust/database-postgres` | Standalone build against PostgreSQL |
| `mysql` | `laravel-rust/database-mysql` | Standalone build against MySQL |

An application selects the driver on its own `laravel-rust` dependency; it does not need the
package features ([`Cargo.toml:50-55`](../Cargo.toml#L50-L55)). The doc build uses `sqlite`
([`Cargo.toml:57-58`](../Cargo.toml#L57-L58)).

## Database

The schema uses portable column types only: `id`, `string`, `big_integer`, `timestamp`, and
framework timestamps. The two foreign keys are package-internal and cascading
([`database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs:27-30`](../database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs#L27-L30),
[`database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs:62-65`](../database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs#L62-L65)).

Arithmetic happens in the sibling packages before a value reaches the database. This package
passes signed `i64` totals to Jambubiji; it does not round or convert units itself.

SQLite ignores `lock_for_update`. PostgreSQL and MySQL serialize the locked writes described in
[Architecture](architecture.md#concurrency).

## CI matrix

`.github/workflows/ci.yml` runs:

| Job | Lines | What it does |
| --- | --- | --- |
| Test (SQLite) | `.github/workflows/ci.yml:20-53` | fmt, clippy, all targets, doctests, all features, docs, `publish --dry-run` |
| Test (PostgreSQL) | `.github/workflows/ci.yml:55-86` | tests and doctests on PostgreSQL 18 |
| Test (MySQL) | `.github/workflows/ci.yml:88-120` | tests and doctests on MySQL 8.4 |
| Playground | `.github/workflows/ci.yml:122-135` | `cargo test -p playground` |
| MSRV | `.github/workflows/ci.yml:137-153` | checks `1.99`, with and without PostgreSQL |
| Package | `.github/workflows/ci.yml:155-164` | `cargo package --list` |

The `justfile` exposes local equivalents: `just lint`, `just test`, `just test-pg`,
`just test-mysql`, `just ci`, and `just ci-full`
([`justfile:3-47`](../justfile#L3-L47)).

## Sibling APIs used

This package calls a narrow surface. Keep these calls in mind when bumping a sibling.

| Package | Calls |
| --- | --- |
| `nanasmadu` | `Catalog::new`, `Catalog::find_item_by_id`, `ItemId::new`, `Item::{id, key, base_unit, ledger_key}` |
| `pisangambon` | `Recipes::new`, `Recipes::find`, `Recipes::explode`, `Recipe::{id, key, output_item_id, output_quantity, output_unit}`, `Explosion::lines`, `ExplosionLine::{item_id, quantity}` |
| `jambubiji` | `Ledger::new`, `Ledger::apply`, `ApplyStock::{new, reference, idempotency_key}`, `ApplyResult::movement`, `Movement::id` |
| `sawomatang` | Not imported by `src`; the test harness registers `SawomatangServiceProvider` because Pisangambon needs the unit registry |

`sawomatang-laravel` is a direct manifest dependency, but `rg sawomatang src` finds nothing. It is
kept for the shared provider stack. Applications need it because Pisangambon resolves units
through the registry.

## Version notes

- Crate version `0.1.2`; `CHANGELOG.md` records `0.1.2` and `0.1.0`
  ([`Cargo.toml:3`](../Cargo.toml#L3), [`CHANGELOG.md:7-28`](../CHANGELOG.md#L7-L28)).
- `0.1.2` added the fulfillment integration surface: `FulfillmentId`, `HasFulfillment`,
  `FULFILLMENT_TABLE`, `FULFILLMENT_COLUMN`, `fulfillment_column`, and the fulfillment lookup
  methods ([`CHANGELOG.md:7-14`](../CHANGELOG.md#L7-L14)).
- `0.1.0` added the five tables, all seven write methods, the movement kinds, and idempotent
  completion, fulfillment, reversal, and waste
  ([`CHANGELOG.md:16-28`](../CHANGELOG.md#L16-L28)).
- No release tag exists in the checked-out history; `git describe --tags` returns the commit.
  Cite `53e46c5`, not a tag.
- The changelog does not mention the unused `InvalidExplosion` and `WasteNotFound` variants, and
  it does not mention the README/docs language. Treat the source as the contract.

## Potential drift

| Item | Observed | Guidance |
| --- | --- | --- |
| Manifest caret ranges | `0.1.0` allows newer `0.1.x`; the lock pins `0.1.0` | Test a bump before publishing. The calls this crate uses exist in Pisangambon `0.1.1`/`0.1.2`, Nanasmadu `0.1.1`/`0.1.2`, and Jambubiji `0.1.1`, but this crate's suite has only run at the lock versions |
| `sawomatang` unused in `src` | Manifest and test harness only | Do not remove without checking the sibling provider chain |
| Unused error variants | `InvalidExplosion`, `WasteNotFound` | Do not document them as active failures |
| No tags | Version in `Cargo.toml` and changelog only | Cite the commit |

No deprecation is declared. No migration beyond the initial five tables exists.

## Sources

- `Cargo.toml:1-68`: version, MSRV, edition, dependencies, features.
- `Cargo.lock:1520-1522`, `:1705-1707`, `:2576-2578`, `:2741-2743`, `:3180-3182`: resolved
  versions.
- `CHANGELOG.md:1-28`: release entries.
- `.github/workflows/ci.yml:20-164`: CI jobs.
- `justfile:3-47`: local commands.
- `src/**/*.rs`: used sibling calls.
