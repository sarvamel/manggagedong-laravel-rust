# Errors and pitfalls

Scope: failure modes of `manggagedong-laravel` and integration mistakes. Version: `0.1.2`
(`53e46c5`). Mirrors: `docs/errors.md`.

## Error contract

`ManggaError` is the only error type; `ManggaResult<T>` is `Result<T, ManggaError>`
(`src/error.rs:1-2`). Match on the variant, not on the `Display` message. The enum does not
implement `PartialEq`, so use `matches!` in tests.

| Variant | Trigger | Recovery | Source |
| --- | --- | --- | --- |
| `InvalidKey` | Key empty, over 150 bytes, or containing whitespace; reference over 255 bytes | Pass a clean key | `src/error.rs:8-12` |
| `InvalidOutlet` | Outlet empty, over 191 bytes, or containing whitespace | Pass a clean outlet | `src/error.rs:13-18` |
| `InvalidQuantity` | Quantity or `order_line_id` is zero or negative | Pass a positive value | `src/error.rs:19-21` |
| `DuplicateKey` | `plan` found the batch key | Reuse the batch or choose another key | `src/error.rs:22-27` |
| `BatchNotFound` | `start`, `complete`, or `cancel` locked no batch | Check the ID | `src/error.rs:28-30` |
| `FulfillmentNotFound` | `reverse_fulfillment` locked no fulfillment | Check the ID | `src/error.rs:31-33` |
| `WasteNotFound` | Never returned | Nothing to handle | `src/error.rs:34-36` |
| `InvalidBatchStatus` | The batch state does not allow the action | Read `status` and choose a valid action | `src/error.rs:37-46` |
| `ItemNotFound` | An item ID does not resolve in Nanasmadu | Create the item | `src/error.rs:47-49` |
| `MissingLedgerKey` | An item that moves stock has no ledger key | Give the item a ledger key | `src/error.rs:50-52` |
| `OutputUnitMismatch` | Recipe output unit differs from item base unit | Fix the recipe or the item | `src/error.rs:53-64` |
| `RecipeNotFound` | A recipe ID does not resolve | Create the recipe | `src/error.rs:65-67` |
| `Recipe` | Pisangambon failed | Read the inner `PisangError` | `src/error.rs:68-70` |
| `Ledger` | Jambubiji failed | Read the inner `LedgerError` | `src/error.rs:71-73` |
| `InvalidExplosion` | Never returned | Nothing to handle | `src/error.rs:74-76` |
| `Database` | A framework operation failed | Read the inner `laravel::Error` | `src/error.rs:77-79` |

## Nested errors

```rust,no_run
use jambubiji_laravel::LedgerError;
use manggagedong_laravel::ManggaError;

fn short_stock(error: &ManggaError) -> Option<(String, String, i64, i64)> {
    match error {
        ManggaError::Ledger(LedgerError::InsufficientBalance(item, location, wanted, left)) => {
            Some((item.clone(), location.clone(), *wanted, *left))
        }
        _ => None,
    }
}
```

`Recipe` and `Ledger` are transparent wrappers. Do not parse their `Display` text; match the
inner enum. `PisangError` and `LedgerError` are public in their own crates.

`unpack` recovers a domain error from a transaction by downcasting in this order: `ManggaError`,
`PisangError`, `LedgerError`, then `Database`
(`src/error.rs:88-101`). A domain error raised inside `db::transaction` keeps its variant.

## Pitfalls

### Matching the message

The messages embed the key, item, quantity, or framework error. They are log text, not a
contract (`src/error.rs:8`, `src/error.rs:20`, `src/error.rs:30`, `src/error.rs:78`).

### Expecting `DuplicateKey` from every write

Only `plan` returns `DuplicateKey`. `fulfill` and `record_waste` are key-idempotent and return
the stored row. A concurrent duplicate that loses the unique index race returns `Database`, not
`DuplicateKey` (`src/services/kitchen/fulfill.rs:38-45`,
`src/services/kitchen/record_waste.rs:30-33`).

### Handling `WasteNotFound` or `InvalidExplosion`

Neither is constructed. `find_waste` returns `Option<Waste>`; no method reports a missing waste
row. Do not write recovery branches for them.

### Treating `plan` as an active-recipe check

`plan` calls `Recipes::find`, which does not filter `active`
(`src/services/kitchen/plan.rs:20`). It also does not check the output item's active flag. A
planned batch can point at an inactive recipe and an inactive item.

### Expecting `plan` to check the outlet

The outlet is a free key, not a foreign key. `plan` only trims it and checks its length
(`src/support/normalize_outlet.rs:3-13`). The same string becomes the ledger location
`outlet:{outlet_key}` at write time.

### Assuming a replay checks the payload

`fulfill` and `record_waste` return the existing row for a matching key before resolving the
recipe or item. Changed fields are ignored
(`src/services/kitchen/fulfill.rs:27-33`, `src/services/kitchen/record_waste.rs:23-25`).

### Assuming `complete` compares its idempotency key on replay

A completed batch returns the stored result regardless of the key. The key is used only in the
first completion's ledger keys (`src/services/kitchen/complete.rs:27-36`).

### Expecting a reversal to re-explode the recipe

Reversal reads the stored `FulfillmentLine` quantities. A recipe edit after the sale does not
change the refund (`src/services/kitchen/reverse_fulfillment.rs:27-47`).

### Expecting `fulfill` to deduct the product

It deducts ingredients only. The sold product's stock movement belongs to the consumer. The
test fixture creates a product with no ledger key for the latte case
(`tests/kitchen.rs:115-148`).

### Assuming every explosion line is above zero

An explosion line that rounds to zero aborts with `InvalidQuantity(0)`, and the transaction
rolls back (`src/services/kitchen/complete.rs:59-61`,
`src/services/kitchen/fulfill.rs:62-64`).

### Using a maximum-length key

The derived ledger keys add suffixes. A fulfillment key near 150 bytes plus a long item ID can
exceed Jambubiji's 191-byte limit and return `Ledger(InvalidKey)`
(`src/services/kitchen/fulfill.rs:36`, `:72`).

### Reporting a reference error separately

A reference over 255 bytes returns `InvalidKey`; there is no reference-specific variant.
Whitespace inside a reference is allowed
(`src/support/normalize_reference.rs:3-22`).

### Waiting for the event inside the transaction

`BatchCompleted` is dispatched after the completion transaction commits
(`src/services/kitchen/complete.rs:123-130`). A listener sees the committed batch. A listener
failure returns an error but does not roll back; a retry does not dispatch again.

### Treating a recipe lookup failure as `Database`

`Recipes::find` returns `PisangResult`; `?` converts it to `Recipe`. A database error in the
recipe lookup is `Recipe(PisangError::Database(..))`. Item lookup errors are mapped to
`Database` at the call site (`src/services/kitchen/mod.rs:30-43`).

### Expecting `BatchNotFound` from a read

`find_batch`, `find_fulfillment`, and `find_waste` return `Ok(None)`. Only the locked writes
return `BatchNotFound` or `FulfillmentNotFound`.

### Cancelling or completing in the wrong state

`cancel` allows only `planned`; `complete` allows only `in_progress`; `start` allows `planned`
and treats `in_progress` as a no-op. A `completed` batch can be completed again but cannot be
started or cancelled (`src/services/kitchen/start.rs:19-30`,
`src/services/kitchen/complete.rs:27-46`, `src/services/kitchen/cancel.rs:18-29`).

### Assuming the batch and fulfillment key rules are the same as outlet rules

Keys are at most 150 bytes; outlets at most 191. Both reject all whitespace; references allow
internal whitespace and only check length.

## Retry matrix

| Error | Same-call retry | Reason |
| --- | --- | --- |
| `DuplicateKey` | No | The batch key exists |
| `Database` after a duplicate race | Yes | The winner is committed |
| `Ledger(KeyConflict)` | No | The key belongs to another movement |
| `Ledger(InsufficientBalance)` | After restocking | The transaction rolled back |
| `Ledger(InvalidKey)` | No | The derived key is too long for Jambubiji |
| `InvalidBatchStatus` | No | The state must change |
| `Recipe` | Inner error decides | A database error may be transient |
| `BatchNotFound` / `FulfillmentNotFound` | No | The ID does not exist |
| `InvalidKey` / `InvalidOutlet` / `InvalidQuantity` | No | The input is invalid |

## Sources

- `src/error.rs:1-101`: all variants, `From<laravel::Error>`, `unpack`.
- `src/services/kitchen/*.rs`: failure sites.
- `src/support/*.rs`: key, outlet, reference, and quantity rules.
- `docs/errors.md`: the long-form table.
