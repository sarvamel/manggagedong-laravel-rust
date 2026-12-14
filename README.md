# manggagedong-laravel-rust

Kitchen production for [Laravel for Rust](https://crates.io/crates/laravel-rust): prep
batches, order-line fulfillment, and waste. The package explodes recipes through
`pisangambon` and writes every stock change to `jambubiji`. It stores the documents and their
ledger links; it never stores a balance.

- Crate: `manggagedong-laravel` `0.1.2`
- Provider: `ManggagedongServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Tables: `manggagedong_batches`, `manggagedong_batch_movements`, `manggagedong_fulfillments`,
  `manggagedong_fulfillment_lines`, `manggagedong_waste`

## What it owns

| Table | Row | Meaning |
| --- | --- | --- |
| `manggagedong_batches` | `PrepBatch` | A planned production run for one recipe version |
| `manggagedong_batch_movements` | `BatchMovement` | One ledger movement written when a batch completed |
| `manggagedong_fulfillments` | `Fulfillment` | One order line that consumed a recipe without a batch |
| `manggagedong_fulfillment_lines` | `FulfillmentLine` | One ledger movement written by a fulfillment |
| `manggagedong_waste` | `Waste` | Stock removed outside a sale |

Schema: [`database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs`](database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs).

## Install

```toml
[dependencies]
manggagedong-laravel = "0.1"
pisangambon-laravel = "0.1"
jambubiji-laravel = "0.1"
nanasmadu-laravel = "0.1"
sawomatang-laravel = "0.1"
laravel-rust = { version = "0.3.0", features = ["database-sqlite"] }
```

Register the providers in this order. Sawomatang supplies the unit registry that pisangambon
uses; Nanasmadu supplies items; Jambubiji supplies the ledger; Manggagedong registers the five
tables.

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

The same order appears in the test harness at
[`tests/common/mod.rs:9-19`](tests/common/mod.rs#L9-L19). Run the application migrations after
registration; the provider adds the package directory through `laravel::db::migrations!`
([`src/provider.rs:4-14`](src/provider.rs#L4-L14)).

## Quick start

Plan a batch against a recipe that outputs `ml` for a stocked item whose base unit is `ml`,
start it, then complete it. Completion explodes the recipe, removes the ingredients from the
outlet, adds the batch output, and records both sides.

```rust
use manggagedong_laravel::{BatchStatus, Kitchen, ManggaResult, NewBatch};

async fn run(recipe_id: i64) -> ManggaResult<()> {
    let kitchen = Kitchen::new();

    let batch = kitchen.plan(NewBatch::new("batch-1", recipe_id, 2_000, "kemang")).await?;
    assert_eq!(batch.status, BatchStatus::Planned);

    kitchen.start(batch.id).await?;

    let result = kitchen
        .complete(batch.id, "manggagedong:batch:batch-1:complete")
        .await?;

    assert_eq!(result.batch.status, BatchStatus::Completed);
    assert_eq!(result.movements.len(), 2);

    Ok(())
}
```

With the test fixture at [`tests/kitchen.rs:76-113`](tests/kitchen.rs#L76-L113), a 1,000 ml
recipe with a 1,000 ml water line, a 2,000 output batch, and 3,000 ml of seeded water leaves
1,000 ml water and creates 2,000 ml cold brew. The second `complete` call returns the same two
movements and changes no balance.

## Fulfill an order line

`fulfill` consumes a recipe without a batch. It writes one `sale` movement per exploded
ingredient and stores the fulfillment as `Done`. A fulfillment with the same key returns the
stored row and consumes nothing.

```rust
use manggagedong_laravel::{FulfillOrderLine, Fulfillment, Kitchen, ManggaResult};

async fn sell(kitchen: &Kitchen, recipe_id: i64) -> ManggaResult<Fulfillment> {
    kitchen
        .fulfill(FulfillOrderLine::new("ff-1", recipe_id, "order-1", 1, "kemang", 2))
        .await
}
```

The fulfillment does not touch the sold product's stock. It deducts the recipe ingredients
only; the sale of the product itself belongs to the consumer. A refund is
`reverse_fulfillment(fulfillment.id)`, which credits every stored line back with a `refund`
movement and marks the row `Reversed`
([`src/services/kitchen/reverse_fulfillment.rs:14-59`](src/services/kitchen/reverse_fulfillment.rs#L14-L59)).

## Record waste

```rust
use manggagedong_laravel::{Kitchen, ManggaResult, NewWaste, Waste, WasteReason};

async fn spill(kitchen: &Kitchen, item_id: i64) -> ManggaResult<Waste> {
    kitchen
        .record_waste(NewWaste::new("waste-1", item_id, 10, "kemang", WasteReason::Spillage))
        .await
}
```

The method writes one `waste` movement for `-quantity` at `outlet:{outlet_key}`. The key is
the idempotency identity: a replay returns the stored row and removes no stock.

## Lifecycle

```text
planned ──start──▶ in_progress ──complete──▶ completed
   │
   └──cancel──▶ cancelled
```

| Action | Allowed states | Idempotent replay | Failure |
| --- | --- | --- | --- |
| `plan` | none | no | `InvalidKey`, `InvalidOutlet`, `InvalidQuantity`, `RecipeNotFound`, `Recipe`, `ItemNotFound`, `MissingLedgerKey`, `OutputUnitMismatch`, `DuplicateKey`, `Database` |
| `start` | `planned` | `in_progress` returns the row | `BatchNotFound`, `InvalidBatchStatus`, `Database` |
| `complete` | `in_progress` | `completed` returns the stored result | `BatchNotFound`, `InvalidBatchStatus`, `Recipe`, `ItemNotFound`, `MissingLedgerKey`, `InvalidQuantity`, `Ledger`, `Database` |
| `cancel` | `planned` | `cancelled` returns the row | `BatchNotFound`, `InvalidBatchStatus`, `Database` |
| `fulfill` | none | same key returns the stored row | `InvalidKey`, `InvalidOutlet`, `InvalidQuantity`, `RecipeNotFound`, `ItemNotFound`, `MissingLedgerKey`, `Recipe`, `Ledger`, `Database` |
| `reverse_fulfillment` | any fulfillment | `reversed` returns `Ok(())` | `FulfillmentNotFound`, `ItemNotFound`, `MissingLedgerKey`, `Ledger`, `Database` |
| `record_waste` | none | same key returns the stored row | `InvalidKey`, `InvalidOutlet`, `InvalidQuantity`, `ItemNotFound`, `MissingLedgerKey`, `Ledger`, `Database` |

The status checks are at
[`src/services/kitchen/start.rs:19-30`](src/services/kitchen/start.rs#L19-L30),
[`src/services/kitchen/complete.rs:27-46`](src/services/kitchen/complete.rs#L27-L46), and
[`src/services/kitchen/cancel.rs:18-29`](src/services/kitchen/cancel.rs#L18-L29).

## Rules

| Rule | Behavior | Source |
| --- | --- | --- |
| Keys are trimmed, 1–150 bytes, no whitespace | A key containing whitespace is rejected; the stored value is the trimmed input | `src/support/normalize_key.rs:3-13` |
| Outlet keys are trimmed, 1–191 bytes, no whitespace | The outlet is a free key, not a foreign key | `src/support/normalize_outlet.rs:3-13` |
| References are trimmed, empty becomes `None`, max 255 bytes | A long reference returns `InvalidKey`, not a reference-specific error | `src/support/normalize_reference.rs:3-22` |
| Quantities must be positive | Batch output, fulfillment quantity, waste quantity, and `order_line_id` are all checked | `src/support/positive.rs:3-9`, `src/services/kitchen/fulfill.rs:23-25` |
| A batch is planned against a recipe by ID | The recipe does not have to be active; `plan` loads it with `Recipes::find` | `src/services/kitchen/plan.rs:20`, `src/services/kitchen/mod.rs:38-43` |
| The recipe output unit must equal the output item's base unit | Completion writes `output_quantity` to the ledger, so a mismatch would misstate stock | `src/services/kitchen/plan.rs:25-32` |
| The output item must have a ledger key | The item must be stocked in Jambubiji; a prepared item without a key is rejected | `src/services/kitchen/plan.rs:23`, `src/services/kitchen/mod.rs:45-47` |
| Batch stock lives at `outlet:{outlet_key}` | Every movement uses that location string | `src/services/kitchen/mod.rs:49-51` |
| Completion is one outer transaction | Movements, rows, and status commit together or not at all | `src/services/kitchen/complete.rs:24-121` |
| Completion writes `prep_out` then `prep_in` | Ingredients leave, the batch output enters, in that order | `src/services/kitchen/complete.rs:55-109` |
| A completed batch is never written twice | A replay reads the stored movements | `src/services/kitchen/complete.rs:27-36` |
| Fulfillment writes `sale`; reversal writes `refund` | Reversal credits the stored line quantities, not a fresh explosion | `src/services/kitchen/fulfill.rs:61-84`, `src/services/kitchen/reverse_fulfillment.rs:33-47` |
| Waste writes `waste` | One movement per waste row | `src/services/kitchen/record_waste.rs:38-44` |
| Every movement stores its `jambubiji` ID | `movement_id` links the document line to the ledger | `src/models/batch_movement.rs:39-40`, `src/models/fulfillment_line.rs:15-16`, `src/models/waste.rs:49-50` |
| No foreign keys to sibling packages | `recipe_id`, `item_id`, and `movement_id` are plain big integers | `database/migrations/2027_01_10_000400_manggagedong_create_kitchen_tables.rs:6-91` |
| `BatchCompleted` is dispatched after commit | A listener sees the committed batch | `src/services/kitchen/complete.rs:123-130`, `src/events.rs:5-12` |

## Recipes and sub-recipes

`complete` and `fulfill` call `Recipes::explode(recipe_id, quantity, &[], true)`. No modifiers
are applied. Sub-recipes expand through pisangambon's `resolve`, so a sub-recipe must be active
and inside its effective window at the time of the call. The root recipe is loaded by ID and
does not have to be active
([`src/services/kitchen/complete.rs:48-50`](src/services/kitchen/complete.rs#L48-L50),
[`src/services/kitchen/fulfill.rs:47`](src/services/kitchen/fulfill.rs#L47)).

An explosion line that rounds to zero aborts the operation with `InvalidQuantity(0)`; both
methods reject a non-positive line before writing stock
([`src/services/kitchen/complete.rs:59-61`](src/services/kitchen/complete.rs#L59-L61),
[`src/services/kitchen/fulfill.rs:62-64`](src/services/kitchen/fulfill.rs#L62-L64)).

## API

| Method | Signature | Returns |
| --- | --- | --- |
| `Kitchen::plan` | `(&self, NewBatch) -> ManggaResult<PrepBatch>` | planned batch |
| `Kitchen::start` | `(&self, i64) -> ManggaResult<PrepBatch>` | in-progress batch |
| `Kitchen::complete` | `(&self, i64, &str) -> ManggaResult<BatchResult>` | completed batch and movements |
| `Kitchen::cancel` | `(&self, i64) -> ManggaResult<PrepBatch>` | cancelled batch |
| `Kitchen::fulfill` | `(&self, FulfillOrderLine) -> ManggaResult<Fulfillment>` | done fulfillment |
| `Kitchen::reverse_fulfillment` | `(&self, i64) -> ManggaResult<()>` | nothing |
| `Kitchen::record_waste` | `(&self, NewWaste) -> ManggaResult<Waste>` | waste row |
| `Kitchen::find_batch` | `(&self, i64) -> ManggaResult<Option<PrepBatch>>` | batch or `None` |
| `Kitchen::batch_movements` | `(&self, i64) -> ManggaResult<Vec<BatchMovement>>` | movements by ID |
| `Kitchen::find_fulfillment` | `(&self, i64) -> ManggaResult<Option<Fulfillment>>` | fulfillment or `None` |
| `Kitchen::fulfillment_lines` | `(&self, i64) -> ManggaResult<Vec<FulfillmentLine>>` | lines by ID |
| `Kitchen::find_waste` | `(&self, i64) -> ManggaResult<Option<Waste>>` | waste or `None` |

Typed-ID helpers are listed under [Consumer integration](#consumer-integration). Full
signatures and return types are in [`docs/usage.md`](docs/usage.md).

## Consumer integration

A consumer refers to a batch or fulfillment by adding an indexed nullable column. The package
exports the column name, the table name, a typed ID, a trait, and a blueprint helper.

```rust
use laravel::db::schema::Blueprint;
use manggagedong_laravel::{BatchId, HasBatch, batch_column};

struct OrderLine {
    batch_id: Option<i64>,
}

impl HasBatch for OrderLine {
    fn batch_id(&self) -> Option<BatchId> {
        self.batch_id.map(BatchId::new)
    }
}

fn lines(table: &mut Blueprint) {
    table.id();
    batch_column(table);
    table.timestamps();
}
```

`batch_column` adds a nullable indexed `batch_id` and no foreign key; `fulfillment_column` does
the same for `fulfillment_id` ([`src/integration.rs:82-92`](src/integration.rs#L82-L92)). The
package does not know the consumer table, and the consumer model does not need the package's
tables.

| Helper | Signature | Source |
| --- | --- | --- |
| `Kitchen::find_batch_by_id` | `(&self, BatchId) -> ManggaResult<Option<PrepBatch>>` | `src/services/kitchen/integration.rs:9-11` |
| `Kitchen::batch_for` | `(&self, &impl HasBatch) -> ManggaResult<Option<PrepBatch>>` | `src/services/kitchen/integration.rs:14-19` |
| `Kitchen::batches_by_ids` | `(&self, &[BatchId]) -> ManggaResult<Vec<PrepBatch>>` | `src/services/kitchen/integration.rs:22-34` |
| `Kitchen::find_fulfillment_by_id` | `(&self, FulfillmentId) -> ManggaResult<Option<Fulfillment>>` | `src/services/kitchen/integration.rs:37-39` |
| `Kitchen::fulfillment_for` | `(&self, &impl HasFulfillment) -> ManggaResult<Option<Fulfillment>>` | `src/services/kitchen/integration.rs:42-47` |
| `Kitchen::find_fulfillment_by_key` | `(&self, &str) -> ManggaResult<Option<Fulfillment>>` | `src/services/kitchen/integration.rs:50-55` |
| `Kitchen::fulfillments_for_order` | `(&self, &str) -> ManggaResult<Vec<Fulfillment>>` | `src/services/kitchen/integration.rs:58-64` |
| `Kitchen::fulfillments_by_ids` | `(&self, &[FulfillmentId]) -> ManggaResult<Vec<Fulfillment>>` | `src/services/kitchen/integration.rs:67-79` |

`batches_by_ids` and `fulfillments_by_ids` return an empty vector for an empty slice and order
by ID. Duplicate IDs in the input collapse in the result.

## Errors

`ManggaError` has 16 variants. Match the variant, not the message; the enum has no `PartialEq`
and the `Display` text embeds the rejected value
([`src/error.rs:1-86`](src/error.rs#L1-L86)).

| Variant | Trigger |
| --- | --- |
| `InvalidKey { key }` | Key empty, over 150 bytes, or containing whitespace; also a reference over 255 bytes |
| `InvalidOutlet { key }` | Outlet empty, over 191 bytes, or containing whitespace |
| `InvalidQuantity(i64)` | A quantity or `order_line_id` is zero or negative |
| `DuplicateKey { key }` | `plan` found an existing batch key |
| `BatchNotFound(i64)` | `start`, `complete`, or `cancel` received an unknown batch ID |
| `FulfillmentNotFound(i64)` | `reverse_fulfillment` received an unknown fulfillment ID |
| `WasteNotFound(i64)` | Declared but never returned by the current code |
| `InvalidBatchStatus { id, status, action }` | The batch state does not allow the action |
| `ItemNotFound(i64)` | An item ID does not resolve in Nanasmadu |
| `MissingLedgerKey(i64)` | An item that must move stock has no `ledger_key` |
| `OutputUnitMismatch { recipe, recipe_unit, item, item_unit }` | The recipe output unit differs from the item base unit |
| `RecipeNotFound(i64)` | A recipe ID does not resolve in Pisangambon |
| `Recipe(PisangError)` | Pisangambon failed, including its database errors |
| `Ledger(LedgerError)` | Jambubiji failed, including insufficient stock |
| `InvalidExplosion` | Declared but never returned by the current code |
| `Database(laravel::Error)` | A framework operation failed |

The full table, recovery advice, and integration pitfalls are in [`docs/errors.md`](docs/errors.md).

## Things to know

- **Replay identity is the key, not the payload.** `fulfill` and `record_waste` return the
  existing row when the key matches, even if the other fields differ. `complete` accepts any
  idempotency key after the batch is completed; the key is used only during the first
  completion. See [`src/services/kitchen/fulfill.rs:27-33`](src/services/kitchen/fulfill.rs#L27-L33)
  and [`src/services/kitchen/complete.rs:27-36`](src/services/kitchen/complete.rs#L27-L36).
- **`plan` does not check that the recipe is active.** Completion can explode an inactive root
  because it loads the recipe by ID. Only sub-recipes are resolved through the active-version
  query.
- **A completed batch cannot be reversed.** There is no un-complete method; correct the stock
  through Jambubiji or plan a compensating batch.
- **A fulfillment does not deduct the sold product.** It deducts ingredients only. The consumer
  owns the product-side stock movement.
- **Idempotency for `complete` is the caller's string.** Use a value unique to the batch. It is
  normalized as a key (1–150 bytes, no whitespace) and becomes a prefix for the ledger keys.
- **Derived ledger keys can exceed Jambubiji's 191-byte limit.** A fulfillment key near 150
  bytes plus a long item ID can overflow the `:line:` key; Jambubiji then returns
  `Ledger(InvalidKey)`.
- **A listener failure after commit surfaces as an error.** The batch is completed and a retry
  returns the stored result without dispatching `BatchCompleted` again.
- **Two declared variants are unused.** `InvalidExplosion` and `WasteNotFound` appear in
  `src/error.rs` but no code path returns them.
- **`sawomatang-laravel` is a manifest dependency, not an import.** The package source does not
  reference it; unit conversion happens inside Pisangambon. The test harness registers
  `SawomatangServiceProvider` because Pisangambon needs the registry
  ([`tests/common/mod.rs:9-18`](tests/common/mod.rs#L9-L18)).

## Tests

```sh
cargo test -p manggagedong-laravel --all-targets --features sqlite
cargo test -p manggagedong-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

At `0.1.2` the suite has 9 kitchen tests, 2 integration tests, and 1 doctest. The kitchen
tests cover plan/start/complete, replay, fulfillment and reversal, waste replay, status guards,
insufficient stock rollback, a prepared output without a ledger key, a unit mismatch, and
cancellation. Run the PostgreSQL and MySQL variants with `just test-pg` and `just test-mysql`.

## Compatibility

Rust 1.99, edition 2024, `laravel-rust` 0.3.0. The lockfile resolves `pisangambon-laravel`,
`nanasmadu-laravel`, `sawomatang-laravel`, and `jambubiji-laravel` at `0.1.0`
([`Cargo.lock:1520-1522`](Cargo.lock#L1520-L1522),
[`Cargo.lock:2576-2578`](Cargo.lock#L2576-L2578),
[`Cargo.lock:2741-2743`](Cargo.lock#L2741-L2743),
[`Cargo.lock:3180-3182`](Cargo.lock#L3180-L3182)). The manifest accepts any `0.1.x` for each.
CI runs SQLite, PostgreSQL 18, MySQL 8.4, the playground, an MSRV check, and a package listing
([`.github/workflows/ci.yml:20-164`](.github/workflows/ci.yml#L20-L164)). Details:
[`docs/compatibility.md`](docs/compatibility.md).

## Documentation

- [`docs/introduction.md`](docs/introduction.md): scope and mental model.
- [`docs/installation.md`](docs/installation.md): providers, configuration, migrations.
- [`docs/usage.md`](docs/usage.md): every method with examples.
- [`docs/architecture.md`](docs/architecture.md): schema, transactions, locks, idempotency.
- [`docs/errors.md`](docs/errors.md): the error contract and recovery.
- [`docs/compatibility.md`](docs/compatibility.md): versions, features, CI, sibling packages.

## License

MIT. See [`LICENSE.md`](LICENSE.md).
