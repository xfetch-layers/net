# Changelog

All notable changes to the `net` layer are documented in this file.

## [0.1.0] - 2026-12-20

- Initial layer with local network monitoring features: `summary`,
  `interfaces`, `routes`, `neighbors`, `ports`, `dns`, `traffic`, `firewall`,
  `wireless`, `review`, `probe` and `report`.
- Reusable logic delegated to the external `netsrs` library.
- Optional `post_render` hook appends a compact network summary line.
- Bilingual English/Spanish feature and structure documentation.
