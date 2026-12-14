# Introduction

`manggagedong-laravel` turns recipes into kitchen work. It plans a production batch, completes
it into stock, consumes recipes for order lines, and records stock that leaves without a sale.
It sits between three sibling packages:

- `pisangambon-laravel` explodes a recipe into ingredient totals.
- `nanasmadu-laravel` owns items and tells the package each item's base unit and ledger key.
- `jambubiji-laravel` owns the stock ledger and applies every movement.

The package owns the documents and the link to the ledger. It does not own balances, prices,
orders, or recipes.

## Three documents

| Document | Use it for | Writes ledger movements |
| --- | --- | --- |
| `PrepBatch` | Planning production ahead of time and completing it in one transaction | `prep_out` for ingredients, `prep_in` for the output |
| `Fulfillment` | Consuming a recipe for one order line without a batch | `sale`, then `refund` on reversal |
| `Waste` | Removing stock because it expired, broke, spilled, or was used for a test | `waste` |

A batch is the only document with a lifecycle: `planned`, `in_progress`, `completed`,
`cancelled`. A fulfillment is `done` or `reversed`. Waste has no status; it is written once.

## What the package does not do

- It does not edit or version recipes. Every batch and fulfillment points at a recipe version.
- It does not store a stock balance. `jambubiji` does, and this package stores the movement ID.
- It does not create items, recipes, or outlets. They come from Nanasmadu, Pisangambon, and the
  caller.
- It does not deduct the sold product on `fulfill`. It deducts the recipe ingredients; the
  product side belongs to the consumer.
- It does not reverse a completed batch. Plan a compensating batch or correct the ledger.
- It does not publish order or kitchen events except `BatchCompleted`.

## The service

`Kitchen` is a zero-sized service. Every method takes `&self`. The multi-step writes run inside
one transaction; `plan` is a single insert.

```rust
use manggagedong_laravel::{Kitchen, NewBatch};

let kitchen = Kitchen::new();
let batch = kitchen.plan(NewBatch::new("batch-1", recipe_id, 2_000, "kemang")).await?;
```

## Provider

`ManggagedongServiceProvider` registers the package migrations and calls `discover`
([`src/provider.rs:4-14`](../src/provider.rs#L4-L14)). Register the sibling providers first;
the test harness uses this order
([`tests/common/mod.rs:9-19`](../tests/common/mod.rs#L9-L19)):

1. `SawomatangServiceProvider` for the unit registry.
2. `NanasmaduServiceProvider` for items.
3. `PisangambonServiceProvider` for recipes.
4. `JambubijiServiceProvider` for the ledger.
5. `ManggagedongServiceProvider` for kitchen documents.

## Stock flow

Every stock write is one `ApplyStock` call at the location `outlet:{outlet_key}`.

| Operation | Movement kind | Delta | Reference |
| --- | --- | --- | --- |
| Complete a batch, ingredient | `prep_out` | `-exploded_quantity` | `batch:{batch_key}` |
| Complete a batch, output | `prep_in` | `output_quantity` | `batch:{batch_key}` |
| Fulfill an order line | `sale` | `-exploded_quantity` | `order:{order_key}` |
| Reverse a fulfillment | `refund` | `line_quantity` | `fulfillment:{fulfillment_key}` |
| Record waste | `waste` | `-waste_quantity` | the supplied reference, or `waste:{waste_key}` |

The package stores the returned `movement_id` on every document line, so an auditor can join a
batch or fulfillment to the ledger without guessing.

## Where to go next

- [Installation](installation.md) for dependencies, providers, and migrations.
- [Usage](usage.md) for every method and its edge cases.
- [Architecture](architecture.md) for the schema, transactions, and idempotency.
- [Errors](errors.md) for the error contract.
- [Compatibility](compatibility.md) for versions and CI.
