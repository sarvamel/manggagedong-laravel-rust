---
name: manggagedong-laravel
description: Use when adding kitchen production to a Laravel for Rust application with manggagedong-laravel 0.1.2: plan and complete prep batches, consume recipes for order lines, reverse a fulfillment, or record waste through the jambubiji ledger.
---

# manggagedong-laravel usage

Package `manggagedong-laravel` `0.1.2` (commit `53e46c5`), Rust `1.99`, analyzed `2026-12-14`.

## 1. Scope

Use this skill when a Laravel for Rust `0.3.0` application must turn recipes into stock
movements. The package supplies `Kitchen`, `PrepBatch`, `BatchStatus`, `BatchMovement`,
`BatchMovementKind`, `Fulfillment`, `FulfillmentStatus`, `FulfillmentLine`, `Waste`,
`WasteReason`, `NewBatch`, `FulfillOrderLine`, `NewWaste`, `BatchResult`, `BatchId`,
`FulfillmentId`, `HasBatch`, `HasFulfillment`, `batch_column`, `fulfillment_column`,
`BatchCompleted`, and `ManggaError`.

Do not use it for recipes, items, prices, orders, or balances. It calls Pisangambon for recipes,
Nanasmadu for items, and Jambubiji for stock.

## 2. Fast path

1. Add `manggagedong-laravel = "0.1"` with `pisangambon-laravel = "0.1"`,
   `jambubiji-laravel = "0.1"`, `nanasmadu-laravel = "0.1"`, and `sawomatang-laravel = "0.1"`.
2. Register the providers in this order: Sawomatang, Nanasmadu, Pisangambon, Jambubiji,
   Manggagedong (`tests/common/mod.rs:9-19`).
3. Make sure the batch output item has a `ledger_key` and the recipe output unit equals its base
   unit; `plan` rejects otherwise.
4. `plan(NewBatch::new(key, recipe_id, quantity, outlet))`, `start(id)`, then
   `complete(id, idempotency_key)`.
5. For an order line that does not use a batch, call `fulfill(FulfillOrderLine::new(...))`.
6. For loss, call `record_waste(NewWaste::new(...))`.

```rust,no_run
use manggagedong_laravel::{BatchResult, Kitchen, ManggaResult, NewBatch};

async fn batch(kitchen: &Kitchen, recipe_id: i64) -> ManggaResult<BatchResult> {
    let batch = kitchen.plan(NewBatch::new("batch-1", recipe_id, 2_000, "kemang")).await?;
    kitchen.start(batch.id).await?;
    kitchen.complete(batch.id, "batch-1:complete").await
}
```

## 3. Non-negotiable rules

- Keys are trimmed, 1–150 bytes, and contain no whitespace
  (`src/support/normalize_key.rs:3-13`). Outlets use the same rule with a 191-byte limit
  (`src/support/normalize_outlet.rs:3-13`).
- Every quantity is positive: batch output, fulfillment quantity, waste quantity, and
  `order_line_id` (`src/support/positive.rs:3-9`, `src/services/kitchen/fulfill.rs:23-25`).
- `plan` requires the recipe output unit to equal the output item's base unit
  (`src/services/kitchen/plan.rs:25-32`).
- `plan` requires the output item to have a `ledger_key`
  (`src/services/kitchen/plan.rs:23`).
- A batch is `planned`, then `in_progress`, then `completed`; a planned batch can instead be
  `cancelled` (`src/models/prep_batch.rs:6-30`).
- `complete` requires `in_progress` and is one outer transaction
  (`src/services/kitchen/complete.rs:24-121`).
- Completion writes `prep_out` for ingredients and `prep_in` for the output, both at
  `outlet:{outlet_key}` (`src/services/kitchen/mod.rs:49-51`,
  `src/services/kitchen/complete.rs:55-109`).
- Fulfillment writes `sale`; reversal writes `refund` from the stored lines; waste writes
  `waste` (`src/services/kitchen/fulfill.rs:61-84`,
  `src/services/kitchen/reverse_fulfillment.rs:33-47`,
  `src/services/kitchen/record_waste.rs:38-44`).
- Fulfillment is key-idempotent and does not deduct the sold product
  (`src/services/kitchen/fulfill.rs:27-33`).
- Every movement stores its Jambubiji `movement_id`; this package stores no balance.
- Keep `laravel-rust` at `0.3.0`; the manifest requires it (`Cargo.toml:42`).

## 4. Footguns

- **Replay ignores the payload:** `fulfill` and `record_waste` return the stored row for a
  matching key, even when other fields differ (`src/services/kitchen/fulfill.rs:27-33`,
  `src/services/kitchen/record_waste.rs:23-25`).
- **`plan` accepts an inactive recipe:** it uses `Recipes::find`, not `resolve`
  (`src/services/kitchen/plan.rs:20`).
- **Only sub-recipes need to be active:** `explode` loads the root by ID but resolves
  sub-recipes through the active-version query
  (`src/services/kitchen/complete.rs:48-50`).
- **Replay of `complete` ignores the key:** any key is accepted after the batch is completed
  (`src/services/kitchen/complete.rs:27-36`).
- **A completed batch cannot be reversed:** there is no un-complete method.
- **A fulfillment does not deduct the product:** the consumer owns the product-side movement.
- **A zero explosion line aborts:** a tiny line that converts to zero returns
  `InvalidQuantity(0)` (`src/services/kitchen/complete.rs:59-61`).
- **Derived ledger keys can exceed 191 bytes:** a fulfillment key near 150 bytes plus a long
  item ID overflows Jambubiji's key limit (`src/services/kitchen/fulfill.rs:36`, `:72`).
- **A too-long reference returns `InvalidKey`,** and whitespace inside a reference is allowed
  (`src/support/normalize_reference.rs:3-22`).
- **Listener failures happen after commit:** a retry does not dispatch `BatchCompleted` again
  (`src/services/kitchen/complete.rs:123-130`).
- **`InvalidExplosion` and `WasteNotFound` are never returned** (`src/error.rs:74-76`).

## 5. Reference map

| Need | Read |
| --- | --- |
| Signatures, returns, fields | [references/api.md](references/api.md) |
| Task recipes | [references/recipes.md](references/recipes.md) |
| Errors, retries, integration pitfalls | [references/errors-and-pitfalls.md](references/errors-and-pitfalls.md) |
| Schema, transactions, concurrency | [references/internals.md](references/internals.md) |
| Versions, features, sibling packages | [references/compatibility.md](references/compatibility.md) |
| Coverage, drift, probes | [references/evidence.md](references/evidence.md) |
| Canonical docs | [../../../docs/introduction.md](../../../docs/introduction.md), [../../../docs/usage.md](../../../docs/usage.md) |

## 6. Verification

Run from the package root:

```sh
cargo test -p manggagedong-laravel --all-targets --features sqlite
cargo test -p manggagedong-laravel --doc --features sqlite
```

Expected at `0.1.2`: 9 kitchen tests, 2 integration tests, and 1 doctest pass. For an
application check, assert a known behavior rather than a count: a 1,000 ml recipe with a
1,000 ml water line, a 2,000 output batch, and 3,000 ml of water leaves 1,000 ml water and
creates 2,000 ml output (`tests/kitchen.rs:76-113`).
