# Changelog

All notable changes to the `net` layer are documented in this file.

## Unreleased

### Added

- `CONTRIBUTING.md`, `SECURITY.md` and `CODE_OF_CONDUCT.md` community and
  security documents, linked from the README.

### Changed

- `netsrs` is declared as the published crates.io dependency
  (`netsrs = "0.1.0"`) for production; guides use hypothetical local workspace
  paths that depend on the workspace layout and clarify that local overrides
  are development-only.
- Feature and README documentation now covers the `netsrs` macOS backend
  (`macos-firewall` backend, `netstat -anv` process lookup, `scutil --dns`
  resolvers, `ipconfig` wireless and `netstat -inb` traffic counters) alongside
  Linux and Windows.

## [0.1.0] - 2026-12-20

- Initial layer with local network monitoring features: `summary`,
  `interfaces`, `routes`, `neighbors`, `ports`, `dns`, `traffic`, `firewall`,
  `wireless`, `review`, `probe` and `report`.
- Reusable logic delegated to the external `netsrs` library.
- Optional `post_render` hook appends a compact network summary line.
- Bilingual English/Spanish feature and structure documentation.
