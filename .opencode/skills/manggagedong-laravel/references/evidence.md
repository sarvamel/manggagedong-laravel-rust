# Evidence

Scope: the documentation set for `manggagedong-laravel` `0.1.2` (commit `53e46c5`), analyzed
`2026-12-14`. This file records what was read, what was checked, and what was not run.

Files covered:

- `README.md`
- `docs/introduction.md`, `docs/installation.md`, `docs/usage.md`, `docs/architecture.md`,
  `docs/errors.md`, `docs/compatibility.md`
- `.opencode/skills/manggagedong-laravel/SKILL.md` and `references/{api,recipes,errors-and-pitfalls,internals,compatibility,evidence}.md`

## 1. Coverage ledger

Every public export in `src/lib.rs:28-40` and every `Kitchen` method has a home in the docs and
the skill.

### Types and constants

| Export | Documented in | Source |
| --- | --- | --- |
| `Kitchen` | README, `docs/usage.md`, `references/api.md` | `src/services/kitchen/mod.rs:19-28` |
| `PrepBatch` | README, `docs/usage.md`, `references/api.md` | `src/models/prep_batch.rs:32-60` |
| `BatchStatus` | README, `docs/architecture.md`, `references/api.md` | `src/models/prep_batch.rs:6-30` |
| `BatchMovement` | README, `docs/architecture.md`, `references/api.md` | `src/models/batch_movement.rs:26-43` |
| `BatchMovementKind` | `docs/architecture.md`, `references/api.md` | `src/models/batch_movement.rs:6-24` |
| `Fulfillment` | README, `docs/usage.md`, `references/api.md` | `src/models/fulfillment.rs:26-50` |
| `FulfillmentStatus` | `docs/usage.md`, `references/api.md` | `src/models/fulfillment.rs:6-24` |
| `FulfillmentLine` | `docs/usage.md`, `references/api.md` | `src/models/fulfillment_line.rs:4-19` |
| `Waste` | README, `docs/usage.md`, `references/api.md` | `src/models/waste.rs:32-53` |
| `WasteReason` | README, `docs/usage.md`, `references/api.md` | `src/models/waste.rs:6-30` |
| `NewBatch` | README, `docs/usage.md`, `references/api.md` | `src/support/types/new_batch.rs:1-32` |
| `FulfillOrderLine` | README, `docs/usage.md`, `references/api.md` | `src/support/types/fulfill_order_line.rs:1-36` |
| `NewWaste` | README, `docs/usage.md`, `references/api.md` | `src/support/types/new_waste.rs:1-43` |
| `BatchResult` | README, `docs/usage.md`, `references/api.md` | `src/support/types/batch_result.rs:1-10` |
| `BatchCompleted` | `docs/architecture.md`, `references/api.md` | `src/events.rs:5-12` |
| `ManggaError`, `ManggaResult` | README, `docs/errors.md`, `references/errors-and-pitfalls.md` | `src/error.rs:1-101` |
| `ManggagedongServiceProvider` | README, `docs/installation.md`, `references/api.md` | `src/provider.rs:6-15` |
| `BatchId` | `docs/usage.md`, `references/api.md` | `src/integration.rs:14-40` |
| `FulfillmentId` | `docs/usage.md`, `references/api.md` | `src/integration.rs:48-74` |
| `HasBatch` | `docs/usage.md`, `references/api.md` | `src/integration.rs:42-46` |
| `HasFulfillment` | `docs/usage.md`, `references/api.md` | `src/integration.rs:76-80` |
| `batch_column` | README, `docs/usage.md`, `references/api.md` | `src/integration.rs:82-86` |
| `fulfillment_column` | README, `docs/usage.md`, `references/api.md` | `src/integration.rs:88-92` |
| `BATCH_TABLE`, `BATCH_COLUMN` | `references/api.md` | `src/integration.rs:5-8` |
| `FULFILLMENT_TABLE`, `FULFILLMENT_COLUMN` | `references/api.md` | `src/integration.rs:9-12` |

### Methods

| Method | Documented in | Source |
| --- | --- | --- |
| `plan` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/kitchen/plan.rs:15` |
| `start` | README, `docs/usage.md`, `references/api.md` | `src/services/kitchen/start.rs:15` |
| `complete` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/kitchen/complete.rs:21` |
| `cancel` | README, `docs/usage.md`, `references/api.md` | `src/services/kitchen/cancel.rs:14` |
| `fulfill` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/kitchen/fulfill.rs:17` |
| `reverse_fulfillment` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/kitchen/reverse_fulfillment.rs:14` |
| `record_waste` | README, `docs/usage.md`, `references/api.md`, `references/recipes.md` | `src/services/kitchen/record_waste.rs:16` |
| `find_batch` | `docs/usage.md`, `references/api.md` | `src/services/kitchen/find.rs:8` |
| `batch_movements` | `docs/usage.md`, `references/api.md` | `src/services/kitchen/find.rs:13` |
| `find_fulfillment` | `docs/usage.md`, `references/api.md` | `src/services/kitchen/find.rs:22` |
| `fulfillment_lines` | `docs/usage.md`, `references/api.md` | `src/services/kitchen/find.rs:30` |
| `find_waste` | `docs/usage.md`, `references/api.md` | `src/services/kitchen/find.rs:39` |
| `find_batch_by_id` | README, `references/api.md` | `src/services/kitchen/integration.rs:9` |
| `batch_for` | README, `docs/usage.md`, `references/api.md` | `src/services/kitchen/integration.rs:14` |
| `batches_by_ids` | README, `docs/usage.md`, `references/api.md` | `src/services/kitchen/integration.rs:22` |
| `find_fulfillment_by_id` | README, `references/api.md` | `src/services/kitchen/integration.rs:37` |
| `fulfillment_for` | README, `docs/usage.md`, `references/api.md` | `src/services/kitchen/integration.rs:42` |
| `find_fulfillment_by_key` | README, `docs/usage.md`, `references/api.md` | `src/services/kitchen/integration.rs:50` |
| `fulfillments_for_order` | README, `docs/usage.md`, `references/api.md` | `src/services/kitchen/integration.rs:58` |
| `fulfillments_by_ids` | README, `docs/usage.md`, `references/api.md` | `src/services/kitchen/integration.rs:67` |

### Behavioral topics

| Topic | Where |
| --- | --- |
| Key, outlet, reference, quantity rules | README `## Rules`, `docs/usage.md`, `references/errors-and-pitfalls.md` |
| Lifecycle and status guards | README `## Lifecycle`, `docs/architecture.md`, `references/internals.md` |
| Transaction boundaries and rollback | `docs/architecture.md`, `references/internals.md` |
| Idempotency, derived ledger keys | README, `docs/architecture.md`, `references/internals.md` |
| Explosion and sub-recipes | README `## Recipes and sub-recipes`, `references/internals.md` |
| Event dispatch after commit | `docs/architecture.md`, `references/errors-and-pitfalls.md` |
| Consumer integration | README `## Consumer integration`, `docs/usage.md`, `references/api.md` |
| Errors and retries | `docs/errors.md`, `references/errors-and-pitfalls.md` |
| Versions, features, CI | `docs/compatibility.md`, `references/compatibility.md` |

## 2. Evidence table

| Claim | Anchor | Verification |
| --- | --- | --- |
| Five tables in one migration | `database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs:4-91` | Read all 91 lines; five `create` blocks; unique indexes on three `key` columns |
| Only package-internal foreign keys, cascading | same file `:27-30`, `:62-65` | Read; `recipe_id`, `item_id`, `movement_id` are `big_integer` with no FK |
| Provider registers migrations and calls `discover` | `src/provider.rs:4-14` | Read the whole file |
| Provider order in tests | `tests/common/mod.rs:9-19` | Read; Sawomatang, Nanasmadu, Pisangambon, Jambubiji, Manggagedong |
| Driver selection from `TEST_DATABASE_URL` | `tests/common/mod.rs:21-34` | Read; defaults to `sqlite::memory:` |
| `plan` validation order and unit check | `src/services/kitchen/plan.rs:15-54` | Read; key, outlet, reference, quantity, recipe, item, unit, duplicate |
| `plan` loads the recipe by ID without an active filter | `src/services/kitchen/plan.rs:20`, `src/services/kitchen/mod.rs:38-43` | Read; `Recipes::find`, not `resolve` |
| `start` idempotent on `in_progress` | `src/services/kitchen/start.rs:15-44` | Read; early return when status is `InProgress` |
| `cancel` only from `planned`; idempotent on `cancelled` | `src/services/kitchen/cancel.rs:14-41` | Read; `Cancelled` returns the row |
| `complete` is one outer transaction | `src/services/kitchen/complete.rs:24-121` | Read; `db::transaction` wraps every ledger call and status update |
| `complete` replay reads stored movements | `src/services/kitchen/complete.rs:27-36` | Read; `Completed` branch returns before ledger calls |
| `prep_out` per line, then one `prep_in` | `src/services/kitchen/complete.rs:55-109` | Read; negative per line, positive output last |
| Derived completion keys | `src/services/kitchen/complete.rs:67`, `:95` | Read; `format!("{prefix}:out:{item_id}")` and `{prefix}:in` |
| `BatchCompleted` after commit | `src/services/kitchen/complete.rs:123-130`, `src/events.rs:5-12` | Read; dispatch after `unpack` of the transaction |
| `fulfill` pre-check returns the stored row | `src/services/kitchen/fulfill.rs:27-35` | Read; query by key before recipe resolution |
| `fulfill` writes `sale` and does not deduct the product | `src/services/kitchen/fulfill.rs:61-84` | Read; only explosion lines are applied |
| `reverse_fulfillment` refunds stored lines | `src/services/kitchen/reverse_fulfillment.rs:27-47` | Read; reads `FulfillmentLine` rows, applies `refund` |
| `record_waste` key-idempotent and writes `waste` | `src/services/kitchen/record_waste.rs:16-61` | Read; pre-check, then one `waste` movement |
| Key rules: 1–150 bytes, no whitespace | `src/support/normalize_key.rs:3-13` | Read |
| Outlet rules: 1–191 bytes, no whitespace | `src/support/normalize_outlet.rs:3-13` | Read |
| Reference rules: trim, max 255, empty to `None` | `src/support/normalize_reference.rs:3-22` | Read |
| Positive quantity guard | `src/support/positive.rs:3-9`, `src/services/kitchen/fulfill.rs:23-25` | Read |
| 16 error variants; no `PartialEq` | `src/error.rs:1-86` | Read; count and derives |
| `unpack` downcast order | `src/error.rs:88-101` | Read; `ManggaError`, `PisangError`, `LedgerError`, `Database` |
| Item lookup failure maps to `Database` | `src/services/kitchen/mod.rs:30-36` | Read; `ManggaError::Database(error.into())` |
| `InvalidExplosion`, `WasteNotFound` never constructed | `src/error.rs:34-36`, `:74-76` | `rg` over `src` finds only declarations |
| Consumer column helpers add no FK | `src/integration.rs:82-92` | Read; `big_integer(...).nullable()` plus `index` |
| Batches by IDs: empty slice, ID order, dedupe | `src/services/kitchen/integration.rs:22-34` | Read |
| Fulfillments for order: trim and exact match | `src/services/kitchen/integration.rs:58-64` | Read |
| Lockfile pins siblings at `0.1.0` | `Cargo.lock:1520-1522`, `:1705-1707`, `:2576-2578`, `:2741-2743`, `:3180-3182` | Read each block |
| Manifest accepts caret `0.1.0` | `Cargo.toml:45-48` | Read |
| Features and docs.rs config | `Cargo.toml:50-58` | Read |
| CI jobs and commands | `.github/workflows/ci.yml:20-164` | Read all job blocks |
| Local commands | `justfile:3-47` | Read |
| Changelog releases | `CHANGELOG.md:7-28` | Read |
| Test fixture numbers | `tests/kitchen.rs:76-113` | Read; 3,000 ml water, 2,000 output, 1,000 ml water left, 2,000 output created |
| Reversal idempotence | `tests/kitchen.rs:137-145` | Read; second reversal keeps the balance |
| Insufficient stock rollback | `tests/kitchen.rs:196-219` | Read; `ManggaError::Ledger`, then success after restocking |
| Cancelling a started batch is refused | `tests/kitchen.rs:295-310` | Read; `InvalidBatchStatus`, status stays `in_progress` |
| Typed-ID integration tests | `tests/integration.rs:53-141` | Read both tests |

## 3. Drift table

| Item | Observation | Effect on docs |
| --- | --- | --- |
| `sawomatang-laravel` in manifest, absent from `src` | `rg sawomatang src` finds nothing; only `tests/common/mod.rs:6`, `:13` and `Cargo.toml:46` | Documented as a provider-chain dependency, not a direct call |
| Manifest caret vs lock pin | `Cargo.toml:45-48` allows newer `0.1.x`; `Cargo.lock` pins `0.1.0` | Compatibility docs state the lock version and warn that the suite ran only there |
| Newer sibling versions exist | Registry has `pisangambon` `0.1.1`/`0.1.2`, `nanasmadu` `0.1.1`/`0.1.2`, `jambubiji` `0.1.1`, `sawomatang` `0.1.1` | Listed in `references/compatibility.md` as untested for this crate |
| `InvalidExplosion`, `WasteNotFound` declared but unused | `rg` finds no constructor | Documented as inactive; recovery code is not recommended |
| No release tags | `git describe --tags --always` prints `53e46c5` | Docs cite the commit and `Cargo.toml` version, not a tag |
| Changelog omits limits and unused variants | `CHANGELOG.md:7-28` lists features only | Source is treated as the contract |
| `Kitchen::find_*` return `Option` | `src/services/kitchen/find.rs:8-41` | Errors doc says reads do not return `*NotFound` |
| `fulfill` checks the recipe outside the transaction | `src/services/kitchen/fulfill.rs:35-45` | Documented; a deactivated recipe still replays by key |

## 4. Probe log

Working directory for every probe: `/root/project/manggagedong-laravel-rust`.

| Probe | Command | Result | Log |
| --- | --- | --- | --- |
| P-001 | `cargo test -p manggagedong-laravel --all-targets --features sqlite` | exit 0; 2 integration tests and 9 kitchen tests passed; 0 failed | `/tmp/opencode/manggagedong-alltargets.log` |
| P-002 | `cargo test -p manggagedong-laravel --doc --features sqlite` | exit 0; 1 doctest passed | `/tmp/opencode/manggagedong-doc.log` |
| P-003 | `cargo fmt --all -- --check` | exit 0; no diff | run in session `2026-12-14`, no log file |
| P-004 | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0; finished with no warnings | `/tmp/opencode/manggagedong-clippy.log` |
| P-005 | `bash /tmp/opencode/manggagedong-anchor-probe.sh` | All markdown links resolve; all backtick file anchors exist and are in range; skill frontmatter has `name` and `description` | `/tmp/opencode/manggagedong-anchor-probe.log` |

P-005 extraction rules: every `](...)` target that is not `http`, `mailto`, or a fragment; every
backtick token ending in `.rs`, `.toml`, `.md`, `.lock`, `.yml`, `.yaml`, or `.sh` with an
optional `:line` or `:line-line` suffix; `*` glob tokens skipped. The first run found one bare
`apply.rs` mention in `docs/architecture.md` (external crate file, not in this repository) and
the not-yet-written `references/evidence.md`; both were fixed before the final run.

Not run:

- No PostgreSQL or MySQL run. Docker is not part of this documentation change; `just test-pg`
  and `just test-mysql` remain the way to cover those drivers.
- No `cargo publish --dry-run`. The docs change does not touch package contents, and CI runs it.
- No MSRV check with `1.99.0`; the local stable toolchain compiled the crate as part of P-001.

## 5. Decision log

1. **Docs language is English.** The existing README and docs were Indonesian. The rest of the
   sibling ecosystem and the target house style are English, so the full set was rewritten
   rather than patched. No source, test, or manifest changed.
2. **The skill lives per package.** Location:
   `.opencode/skills/manggagedong-laravel/`, named after the crate. The skill is a usage guide,
   not a copy of the docs: the six references hold the detail and link back to `docs/`.
3. **`plan` is documented as an ID lookup, not an active-recipe check.** This is the observed
   code path (`Recipes::find`). The docs do not promise an active filter that does not exist.
4. **`fulfill` and `record_waste` are documented as key-idempotent.** Their pre-check returns the
   stored row regardless of other fields. `DuplicateKey` is documented for `plan` only.
5. **Derived ledger key limits are documented as a real failure mode.** The code appends
   `:line:{item_id}` and `:reverse:{item_id}` to a key that can be 150 bytes, and Jambubiji's
   limit is 191 bytes. The docs state the overflow instead of assuming normal key lengths.
6. **Unused error variants are marked inactive, not removed.** They are public API; removing
   them is a source change outside this task. The docs tell callers not to branch on them.
7. **`sawomatang` is documented as provider-chain only.** It is a manifest dependency with no
   `src` import; the docs explain why it is still required by Pisangambon.
8. **No tag is invented.** The repository has no release tags, so the docs cite `53e46c5` and
   the crate version.
9. **No claim about PostgreSQL or MySQL behavior was added beyond the code and CI read.** The
   lock-based serialization is described from `lock_for_update` usage; only SQLite was executed
   locally.
10. **Docs and skill mirror each other by section, not by copy.** Each reference points to the
    canonical `docs/` page, so a future edit has one primary home per topic.

## Verification limits

- The behavior described comes from reading `src`, `tests`, `Cargo.toml`, `Cargo.lock`,
  `CHANGELOG.md`, `justfile`, and `.github/workflows/ci.yml`, plus the P-001 to P-005 probes.
- Only SQLite was exercised. PostgreSQL and MySQL are documented from the migration and lock
  usage, not from a run.
- The documentation says nothing about performance or scale; no benchmark was run.
