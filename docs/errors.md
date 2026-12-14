# Errors

`ManggaError` is the only error type returned by the package; `ManggaResult<T>` is
`Result<T, ManggaError>` ([`src/error.rs:1-2`](../src/error.rs#L1-L2)). Match the variant, not
the `Display` message. The enum implements `Clone` and `Debug` but not `PartialEq`, so use
`matches!` in tests.

## Variants

| Variant | Trigger | Recovery | Source |
| --- | --- | --- | --- |
| `InvalidKey { key }` | Key empty, over 150 bytes, or containing whitespace; also a reference over 255 bytes | Pass a key with no whitespace and at most 150 bytes | `src/error.rs:8-12` |
| `InvalidOutlet { key }` | Outlet empty, over 191 bytes, or containing whitespace | Pass an outlet key within the limit | `src/error.rs:13-18` |
| `InvalidQuantity(i64)` | A quantity or `order_line_id` is zero or negative | Pass a positive value | `src/error.rs:19-21` |
| `DuplicateKey { key }` | `plan` found a batch with the same key | Reuse the batch or choose another key | `src/error.rs:22-27` |
| `BatchNotFound(i64)` | `start`, `complete`, or `cancel` locked no batch | Check the ID | `src/error.rs:28-30` |
| `FulfillmentNotFound(i64)` | `reverse_fulfillment` locked no fulfillment | Check the ID | `src/error.rs:31-33` |
| `WasteNotFound(i64)` | Not returned by the current code | None | `src/error.rs:34-36` |
| `InvalidBatchStatus { id, status, action }` | The batch state does not allow the action | Read the status and choose a valid action | `src/error.rs:37-46` |
| `ItemNotFound(i64)` | An item ID does not resolve in Nanasmadu | Create the item | `src/error.rs:47-49` |
| `MissingLedgerKey(i64)` | An item that must move stock has no `ledger_key` | Give the item a ledger key or do not stock it | `src/error.rs:50-52` |
| `OutputUnitMismatch { recipe, recipe_unit, item, item_unit }` | The recipe output unit differs from the output item's base unit | Fix the recipe or the item unit | `src/error.rs:53-64` |
| `RecipeNotFound(i64)` | A recipe ID does not resolve in Pisangambon | Create or activate the recipe | `src/error.rs:65-67` |
| `Recipe(PisangError)` | Pisangambon failed, including its database errors | Read the wrapped error | `src/error.rs:68-70` |
| `Ledger(LedgerError)` | Jambubiji failed, including insufficient stock | Read the wrapped error | `src/error.rs:71-73` |
| `InvalidExplosion` | Not returned by the current code | None | `src/error.rs:74-76` |
| `Database(laravel::Error)` | A framework operation failed | Read the wrapped error | `src/error.rs:77-79` |

## Nested errors

`Recipe` and `Ledger` are transparent wrappers, not string errors. Match the inner variant when
the caller can act on it:

```rust
use jambubiji_laravel::LedgerError;
use manggagedong_laravel::{ManggaError, ManggaResult};

fn is_short_stock(error: &ManggaError) -> bool {
    matches!(
        error,
        ManggaError::Ledger(LedgerError::InsufficientBalance(_, _, _, _))
    )
}
```

`PisangError` and `LedgerError` are the sibling packages' public enums. Their variants and
recovery steps belong to those packages.

`unpack` recovers a domain error from a transaction by downcasting in this order: `ManggaError`,
`PisangError`, `LedgerError`, then `Database`
([`src/error.rs:88-101`](../src/error.rs#L88-L101)). This is why a `ManggaError` returned inside
`db::transaction` keeps its variant instead of becoming `Database`.

## Message text is not a contract

The `Display` strings embed the rejected key, item ID, quantity, or framework error. They are
useful in logs and tests, but not stable. Match variants
([`src/error.rs:8`](../src/error.rs#L8), [`src/error.rs:30`](../src/error.rs#L30),
[`src/error.rs:78`](../src/error.rs#L78)).

## Two variants are unused

`InvalidExplosion` and `WasteNotFound` are declared and never constructed. `rg` finds only the
declarations. Do not write recovery code for them. `Waste` lookups return `None`; there is no
waste operation that reports a missing row.

## Status errors

`InvalidBatchStatus` carries the current status and the rejected action as strings. The action is
`start`, `complete`, or `cancel`. The same batch can produce different errors:

| Call | Status | Error |
| --- | --- | --- |
| `start` | `completed` | `InvalidBatchStatus { action: "start" }` |
| `start` | `cancelled` | `InvalidBatchStatus { action: "start" }` |
| `complete` | `planned` | `InvalidBatchStatus { action: "complete" }` |
| `complete` | `cancelled` | `InvalidBatchStatus { action: "complete" }` |
| `cancel` | `in_progress` | `InvalidBatchStatus { action: "cancel" }` |
| `cancel` | `completed` | `InvalidBatchStatus { action: "cancel" }` |

`start` on `in_progress` and `cancel` on `cancelled` are not errors; they return the row.

## Retry rules

| Error | Retry the same call? | Why |
| --- | --- | --- |
| `DuplicateKey` | No | The key exists; a replay of `plan` always fails |
| `Database` | Maybe | A concurrent duplicate key race in `fulfill` or `record_waste` is safe to retry; the winner is visible after commit |
| `Ledger(KeyConflict)` | No | The ledger key belongs to a different movement |
| `Ledger(InsufficientBalance)` | After restocking | The transaction rolled back |
| `InvalidBatchStatus` | No | The state must change first |
| `Recipe` | Depends on the inner error | A database error may be transient |
| `BatchNotFound` / `FulfillmentNotFound` | No | The ID does not exist |

A retry of `complete` on a completed batch returns the stored result and is always safe. A retry
of `fulfill` or `record_waste` with the same key returns the stored row and is always safe.
A retry of `reverse_fulfillment` is a no-op after the first success.

## Common mistakes

### Treating `plan` as an active-recipe check

`plan` loads the recipe with `Recipes::find`, which does not filter on `active`. A planned batch
can point at an inactive version. See [Architecture](architecture.md#write-paths).

### Expecting `DuplicateKey` from `fulfill` or `record_waste`

Those methods are idempotent by key: a matching key returns the stored row. `DuplicateKey` is
only returned by `plan`. A concurrent insert that loses the unique index race returns
`Database`, not `DuplicateKey`.

### Expecting `WasteNotFound`

It is never returned. `find_waste` returns `Ok(None)`, and `record_waste` creates or replays.

### Matching on the whole `ManggaError` in a test

The enum has no `PartialEq`. Use `matches!(error, ManggaError::InvalidBatchStatus { .. })` or
match the fields explicitly.

### Assuming a reference error is separate

A reference over 255 bytes returns `InvalidKey`, not a reference-specific variant
([`src/support/normalize_reference.rs:15-19`](../src/support/normalize_reference.rs#L15-L19)).
Whitespace inside a reference is allowed; only length is checked after trimming.

### Assuming a listener error rolls back

`BatchCompleted` is dispatched after commit. A listener failure returns an error, but the batch
is completed. A retry does not dispatch again. See [Architecture](architecture.md#event).

### Treating a recipe database failure as `Database`

`Recipes::find` returns `PisangResult`, and `?` converts it to `Recipe`. A database failure in
the recipe lookup is `Recipe(PisangError::Database(..))`. Item lookup failures are mapped to
`Database` at the call site. See [Architecture](architecture.md#error-boundary).
