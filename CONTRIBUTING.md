# Contributing to the xfetch net layer

Thanks for taking the time to improve the `net` layer.

## Understand the architecture first

Before changing code, read the project architecture and structure
documentation. Contributions must comply with the documented structural
requirements, feature boundaries and code layout:

- [Structure model (English)](docs/en/structure.md) ·
  [Modelo estructural (Español)](docs/es/estructura.md)
- [Architecture](docs/en/structure/01-architecture.md) ·
  [Arquitectura](docs/es/structure/01-architecture.md)
- [Code layout](docs/en/structure/02-code-layout.md) ·
  [Layout del código](docs/es/structure/02-code-layout.md)
- [Candidates and boundaries](docs/en/structure/05-candidates-and-boundaries.md) ·
  [Candidatas y límites](docs/es/structure/05-candidates-and-boundaries.md)

In particular, keep the layer protocol, CLI surface, help and rendering in this
layer, keep reusable network logic in `netsrs`, respect the documented module
and feature boundaries, and do not duplicate responsibilities owned by the
`dev`, `git` or `security` layers. If a change affects the documented structure,
update both language versions of the documentation in the same contribution.

## Development setup

- Rust 1.97.0 or newer (edition 2024).
- Reusable network logic lives in the external `rscluster/netsrs` crate.
  Production and released builds use the published crates.io dependency
  (`netsrs = "0.1.0"`). Do not commit local path overrides: an ignored
  `.cargo/config.toml` may be used only for local development against an
  unpublished checkout.

Run the local validation before pushing:

```bash
bash scripts/ci.sh
```

It runs the same checks as the pull request workflows (format, Clippy, tests,
catalog generation check, JSON validation, artifact schema check and the
RustSec audit when `cargo-audit` is installed). The individual commands are:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json >/dev/null
cargo install --locked cargo-audit
cargo audit
```

## Making changes

1. Keep reusable network models, parsers, rules and collectors in `netsrs`;
   this layer owns the layer protocol, CLI surface, help and rendering.
2. Keep snapshot, review and report commands read-only and local by default.
   Active network operations (`dns query` and `probe`) stay explicit and
   bounded.
3. Never print credentials, tokens, Wi-Fi SSIDs or private network data unless
   the user explicitly requests it; SSIDs stay redacted unless `--show-ssid`
   is passed.
4. Add tests next to the code they exercise and cover JSON and text rendering
   when output changes.
5. Update English and Spanish documentation together when behavior changes.
6. Update `CHANGELOG.md` under `Unreleased` when behavior or documentation
   changes.

## Documentation

Documentation is bilingual. English files live under `docs/en/` and Spanish
files under `docs/es/`; keep corresponding files and sections aligned. Update
`docs/README.md` if you add or rename a page.

## Pull requests

- Target the `dev` branch. `main` is the release branch; maintainers merge
  `dev` into `main` for releases.
- Describe the problem, the behavior change and the commands or documentation
  affected.
- List the commands you ran to verify the change.
- Keep changes focused; avoid unrelated refactoring in the same pull request.
- Confirm that documentation and changelog entries are included when relevant.

By contributing, you agree that your contributions are licensed under
GPL-3.0-only, the same license as this project.
