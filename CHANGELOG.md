# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.0 - 2026-12-11

### Added

- Prep batches in `mangga_batches` and their movements in `mangga_batch_movements`.
- Order-line consumption in `mangga_fulfillments` and `mangga_fulfillment_lines`.
- Stock loss in `mangga_waste`.
- `Kitchen::plan`, `start`, `complete`, `fulfill`, `reverse_fulfillment`, and
  `record_waste`.
- Completion writes `prep_out` and `prep_in` movements; fulfillment writes `sale`;
  reversal writes `refund`; waste writes `waste`.
- Idempotent completion, fulfillment, reversal, and waste through stored rows and
  movement keys.
