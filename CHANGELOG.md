# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.8 - 2026-12-15

### Changed

- Bump crate and internal dependency versions for release consistency.

## 0.1.2 - 2026-12-13

### Added

- Consumer integration surface for fulfillments: `FulfillmentId`, `HasFulfillment`,
  `FULFILLMENT_TABLE`, `FULFILLMENT_COLUMN`, and `fulfillment_column`.
- `Kitchen::find_fulfillment_by_id`, `fulfillment_for`, `find_fulfillment_by_key`,
  `fulfillments_for_order`, and `fulfillments_by_ids`.

## 0.1.0 - 2026-12-11

### Added

- Prep batches in `manggagedong_batches` and their movements in `manggagedong_batch_movements`.
- Order-line consumption in `manggagedong_fulfillments` and `manggagedong_fulfillment_lines`.
- Stock loss in `manggagedong_waste`.
- `Kitchen::plan`, `start`, `complete`, `fulfill`, `reverse_fulfillment`, and
  `record_waste`.
- Completion writes `prep_out` and `prep_in` movements; fulfillment writes `sale`;
  reversal writes `refund`; waste writes `waste`.
- Idempotent completion, fulfillment, reversal, and waste through stored rows and
  movement keys.
