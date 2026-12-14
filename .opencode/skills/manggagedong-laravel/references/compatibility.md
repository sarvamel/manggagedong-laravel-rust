# Compatibility

Scope: versions, features, CI, and the sibling APIs this package depends on. Version: `0.1.2`
(`53e46c5`). Mirrors: `docs/compatibility.md`.

## Supported matrix

| Item | Range | Evidence |
| --- | --- | --- |
| Crate | `manggagedong-laravel` `0.1.2` | `Cargo.toml:2-3` |
| Rust | `1.99` or newer | `Cargo.toml:5` |
| Edition | 2024 | `Cargo.toml:4` |
| `laravel-rust` | `0.3.0` with `database` | `Cargo.toml:42` |
| `pisangambon-laravel` | `0.1.0` (caret) | `Cargo.toml:45` |
| `sawomatang-laravel` | `0.1.0` (caret) | `Cargo.toml:46` |
| `nanasmadu-laravel` | `0.1.0` (caret) | `Cargo.toml:47` |
| `jambubiji-laravel` | `0.1.0` (caret) | `Cargo.toml:48` |

The lockfile resolves the siblings at exactly `0.1.0`:

| Package | Lock lines |
| --- | --- |
| `jambubiji-laravel` | `Cargo.lock:1520-1522` |
| `laravel-rust` | `Cargo.lock:1705-1707` |
| `nanasmadu-laravel` | `Cargo.lock:2576-2578` |
| `pisangambon-laravel` | `Cargo.lock:2741-2743` |
| `sawomatang-laravel` | `Cargo.lock:3180-3182` |

## Features

| Feature | Enables | Purpose |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | Standalone build, docs.rs |
| `postgres` | `laravel-rust/database-postgres` | Standalone build against PostgreSQL |
| `mysql` | `laravel-rust/database-mysql` | Standalone build against MySQL |

Applications choose the driver on their own `laravel-rust` dependency; they do not need these
features (`Cargo.toml:50-55`). The docs build enables `sqlite` (`Cargo.toml:57-58`).

## Database portability

The migration uses `id`, `string`, `big_integer`, `timestamp`, and framework timestamps only.
The two foreign keys are package-internal and cascading
(`database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs:27-30`,
`:62-65`). No partial indexes, no vendor-specific column types, no generated columns.

Unit conversion and rounding happen inside Pisangambon before this package sees a quantity.
This package passes signed `i64` totals to Jambubiji; it does not convert units.

`lock_for_update` is a no-op on SQLite. PostgreSQL and MySQL serialize the locked writes
described in [internals.md](internals.md#concurrency).

## CI matrix

| Job | Lines | What it runs |
| --- | --- | --- |
| Test (SQLite) | `.github/workflows/ci.yml:20-53` | fmt, clippy, all targets, doctests, `--all-features` check, docs, `publish --dry-run` |
| Test (PostgreSQL) | `.github/workflows/ci.yml:55-86` | all targets and doctests on `postgres:18-alpine` |
| Test (MySQL) | `.github/workflows/ci.yml:88-120` | all targets and doctests on `mysql:8.4` |
| Playground | `.github/workflows/ci.yml:122-135` | `cargo test -p playground` |
| MSRV | `.github/workflows/ci.yml:137-153` | `cargo check` on `1.99.0`, with and without `postgres` |
| Package | `.github/workflows/ci.yml:155-164` | `cargo package --list` |

The SQLite job is the only one that lints and builds docs. A formatting or clippy failure stops
the pipeline before the database jobs.

Local equivalents (`justfile:3-47`):

```sh
just test              # SQLite, all targets and doctests
just test-playground
just test-pg           # Docker + PostgreSQL
just test-mysql        # Docker + MySQL
just lint              # fmt --check and clippy -D warnings
just ci                # lint + test + playground + docs + publish-dry-run
just ci-full           # ci + test-pg + test-mysql
```

## Sibling API surface used

Bumping a sibling requires checking these calls.

| Package | Calls |
| --- | --- |
| `nanasmadu` | `Catalog::new`, `Catalog::find_item_by_id`, `ItemId::new`, `Item::{id, key, base_unit, ledger_key}` |
| `pisangambon` | `Recipes::new`, `Recipes::find`, `Recipes::explode`, `Recipe::{id, key, output_item_id, output_quantity, output_unit}`, `Explosion::lines`, `ExplosionLine::{item_id, quantity}` |
| `jambubiji` | `Ledger::new`, `Ledger::apply`, `ApplyStock::{new, reference, idempotency_key}`, `ApplyResult::movement`, `Movement::id` |
| `sawomatang` | None in `src`; the test harness registers `SawomatangServiceProvider` because Pisangambon needs the unit registry |

`rg sawomatang src` returns nothing. The dependency exists because the runtime provider stack
includes it; the package does not call it directly (`tests/common/mod.rs:6-19`).

## Version history

| Version | Date | Changes |
| --- | --- | --- |
| `0.1.2` | 2026-12-13 | Fulfillment integration surface: `FulfillmentId`, `HasFulfillment`, `FULFILLMENT_TABLE`, `FULFILLMENT_COLUMN`, `fulfillment_column`, and the fulfillment lookup methods (`CHANGELOG.md:7-14`) |
| `0.1.0` | 2026-12-11 | Five tables, seven write methods, movement kinds, idempotent completion, fulfillment, reversal, and waste (`CHANGELOG.md:16-28`) |

There is no release tag in the checked-out history; `git describe --tags --always` prints
`53e46c5`. Cite the commit, not a tag.

## Drift to watch

| Item | Observed | Guidance |
| --- | --- | --- |
| Sibling caret ranges | Manifest allows any `0.1.x`; lock pins `0.1.0` | The used calls exist in Pisangambon `0.1.1`/`0.1.2`, Nanasmadu `0.1.1`/`0.1.2`, Jambubiji `0.1.1`, and Sawomatang `0.1.1`, but this suite has only run at the lock versions |
| `sawomatang` import-free | Manifest and test harness only | Do not remove it without checking the provider chain; Pisangambon needs the registry |
| Unused error variants | `InvalidExplosion`, `WasteNotFound` | Not part of the active contract |
| No tags | Version lives in `Cargo.toml` and `CHANGELOG.md` | Cite the commit and crate version |
| Changelog scope | Records features only | Treat source as the contract for behavior and limits |

No deprecation is declared. The initial migration is the only migration; there is no upgrade
path to test yet.

## Upgrade checklist

1. Bump `pisangambon-laravel`, `nanasmadu-laravel`, `jambubiji-laravel`, and `sawomatang-laravel`
   together; they share `laravel-rust` `0.3.0`.
2. Read the sibling changelogs for changes to the calls in the table above.
3. Run `just ci-full` for SQLite, PostgreSQL, and MySQL.
4. Check the derived ledger keys against Jambubiji's key limit. A near-150-byte fulfillment key
   plus a long item ID can exceed 191 bytes.
5. Re-check the doctest count; the doc example compiles as one doctest.

## Sources

- `Cargo.toml:1-68`: crate metadata, dependencies, features, docs.rs.
- `Cargo.lock:1520-1522`, `:1705-1707`, `:2576-2578`, `:2741-2743`, `:3180-3182`.
- `CHANGELOG.md:1-28`: releases.
- `.github/workflows/ci.yml:20-164`: jobs.
- `justfile:3-47`: local commands.
- `tests/common/mod.rs:1-34`: provider order and driver selection.
- `src/**/*.rs`: sibling calls.
