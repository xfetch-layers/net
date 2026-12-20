# Structure

> X: **Feature-first modular monolith: one installable layer crate with features as vertical slices that own commands, parsing, IO and tests, backed by external `rscluster` crates for reusable network logic; module façades, explicit command dispatch, a thin protocol core, and each feature's documentation separated from code under `docs/<lang>/features/`.**

## Where everything lives

Four top-level territories separate code, documentation, automation and layer
metadata. Arrows explain what belongs at each level and what may live inside.

```text
net/                                  -> repository root: one installable layer
├── Cargo.toml, Cargo.lock, xfetch-layer.json, index.json, README.md, CHANGELOG.md
│                                     -> crate, layer manifest, catalog entry, entry point and history
├── src/                              -> CODE ONLY: no Markdown files live here
│   ├── main.rs                       -> binary entry point; calls features::run()
│   └── features/                     -> one folder per feature (vertical slice)
│       ├── mod.rs, feature.rs, layer.rs, registry.rs -> thin protocol core and feature registry
│       ├── help.rs                   -> top-level progressive --help
│       ├── util/                     -> shared helpers by concern (args, fs, process, format, ...)
│       └── <feature>/                -> mod.rs (Feature impl + dispatch) + help.rs (+ tests.rs when present)
│           └── <subcommand>/         -> mod.rs + help.rs (+ tests.rs when present) + support files (detect, render, options, ...)
│           ├── <group>/              -> optional group façade + group helpers + subcommand folders
│           └── <helper>.rs           -> feature-wide helpers
├── docs/                             -> DOCUMENTATION ONLY: mirrors languages
│   ├── README.md                     -> documentation index
│   ├── en/                           -> guides 01–07, structure.md map/index, features/<feature>.md, structure/*.md
│   └── es/                           -> guías 01–07, estructura.md map/index, features/<feature>.md, structure/*.md
├── scripts/                          -> generate_catalog.py, ci.sh and native-artifacts.sh
└── .github/workflows/                -> ci.yml, security.yml and native-artifacts.yml
```

## Where the logic lives: `rscluster`

The reusable logic for the `net` layer lives in the **`rscluster`**
organization: every crate is a complete repository of its own
(`rscluster/<crate>`) with its crate, tests, README, license, changelog, CI and
release cycle. The layer consumes those crates as versioned dependencies
published on crates.io; it does not vendor or copy their code.

The split mirrors the `dev` layer with `reviewers` and `dirrs`:

- **`rscluster/<crate>` repositories** hold the reusable network logic: data
  models, parsers for OS network snapshots, address and CIDR helpers, review
  rules, protocol/config parsers, report schemas and renderers that do not
  depend on xfetch or on the layer crate.
- **`xfetch-layers/net`** owns the layer protocol, CLI surface, feature
  dispatch, progressive help, JSON/text presentation, bounded IO orchestration
  and layer-specific glue.
- **Dependency direction is one way:** the layer depends on `rscluster` crates,
  never the other way around. `rscluster` crates do not know about layers,
  xfetch or the net CLI.

During local multi-repo development, an ignored `.cargo/config.toml` may
temporarily patch a crate to a local workspace checkout; the relative path
depends on your workspace layout (for example `../path/to/<crate>`). Production
and released builds must use crates.io versions declared in `Cargo.toml`, and
CI never applies local patches. See
[Development](structure/04-development.md).

## Rules of place and subdivision

- **Domains never mix.** Code lives under `src/`, docs under `docs/`,
  automation under `scripts/` and `.github/`, metadata at the root. No `.md`
  file belongs under `src/`.
- **Reusable logic lives in an external crate.** Pure models, parsers,
  classifiers, review rules and protocol helpers are published as complete
  `rscluster/<crate>` repositories and declared as version-only dependencies.
  The layer keeps CLI parsing, IO orchestration and presentation.
- **One feature = one code folder + one doc file per language.** A feature
  `<feature>` lives in `src/features/<feature>/` and is documented in
  `docs/en/features/<feature>.md` and `docs/es/features/<feature>.md`.
  `mod.rs` is its façade; each subcommand gets a folder with `mod.rs` plus
  short support modules; feature-wide helpers stay at the feature root; helpers
  shared by several features live in `util/`. Tests stay beside their module.
- **Docs mirror by language and audience.** `docs/en/` and `docs/es/` each hold
  general guides, `structure.md`/`estructura.md` as essential map and index,
  `features/` with one full-morphology file per feature, and `structure/` with
  the detailed chapters linked below. `docs/README.md` indexes both languages.
- **Thin core, explicit growth.** `main.rs`, `layer.rs`, `registry.rs` and
  `feature.rs` stay thin. Adding a feature adds one slice, two feature docs,
  links and tests; adding a subcommand adds one folder and its section in both
  feature docs.

## Summary of the rest

This page is the essential map; remaining material is split into focused docs:

- **Model and architecture:** one installable layer crate with feature modules,
  using external `rscluster` crates for reusable network logic; feature-first
  modular monolith with façades, command dispatch and collect → model → render.
- **Code and packaging:** repository tree, module split conventions, layer
  manifest, catalog entry and release checklist.
- **Development and scope:** adding features/commands, contracts, validation,
  local install, `xfetch-layer-api` dependency model, `rscluster` crate
  workflow, candidate features and boundaries with the `dev`, `git` and
  `security` layers.

## Structure detail index

- [01 Architecture](structure/01-architecture.md) — model, why it exists, design pattern and conventions.
- [02 Code layout](structure/02-code-layout.md) — repository tree, thin core, feature split conventions and rscluster boundary.
- [03 Layer and release](structure/03-layer-and-release.md) — manifest, catalog entry, release checklist and rscluster dependencies.
- [04 Development](structure/04-development.md) — adding features, contracts, validation, local install and dependencies.
- [05 Candidates and boundaries](structure/05-candidates-and-boundaries.md) — candidate network features, rscluster library candidates and layer boundaries.
