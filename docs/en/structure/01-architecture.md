# Architecture

[Structure index](../structure.md) · [Español](../../es/structure/01-architecture.md)

## One repository, one layer, many features

`xfetch-layers/net` is a **single layer**. It is installed once:

```bash
xfetch layer install net
```

and exposes a set of local network monitoring features:

```bash
xfetch net summary
xfetch net interfaces
xfetch net routes
xfetch net neighbors
xfetch net ports
xfetch net dns
xfetch net traffic
xfetch net firewall
xfetch net wireless
xfetch net review
```

The features are modules in one crate. They are not independent layers and do
not have independent catalog entries. Adding a feature means updating the same
`net` layer. The example set above is the candidate surface described in
[Candidates and boundaries](05-candidates-and-boundaries.md); the initial
feature slices are chosen before implementation starts.

Reusable network logic lives in external crates published from the `rscluster`
organization ([rscluster](https://github.com/rscluster)): snapshot models and
parsers, address/CIDR helpers, review rules, configuration parsers, report
schemas and renderers. Each crate is a complete repository of its own with its
own tests, README, license, CI and release cycle, consumed as a versioned
dependency from crates.io. This is the same model the `dev` layer uses with
[`reviewers`](https://github.com/rscluster/reviewers) and
[`dirrs`](https://github.com/rscluster/dirrs). Git state lives in the separate
`git` layer; security inventory, signing and key handling live in the separate
`security` layer.

## Why this model

- One install, one update, one version.
- Shared argument parsing, JSON output, help and tests.
- No catalog noise: one entry, `net`.
- Feature boundaries stay inside `src/features/`; reusable logic lives in
  `rscluster` crates with independent versioning.
- The layer can grow without multiplying repositories or install steps.
- Network knowledge stays reusable outside xfetch.

## Architecture and design pattern

The layer is a pragmatic **modular monolith** organized **feature-first**
(package-by-feature, not package-by-layer). Each top-level directory under
`src/features/` is a vertical slice that owns the commands, parsing, IO
orchestration and output for one network domain. Adding a feature adds a slice;
it does not add a crate, a repository or a catalog entry.

Inside a slice the code follows four ideas:

1. **Module façade.** A feature folder exposes a small, stable surface from its
   `mod.rs`. The feature `mod.rs` owns the `Feature` implementation, command
   dispatch and feature-level help. Group façades only declare submodules and
   re-export with `pub(crate) use` the items other code may use; feature modules
   re-export only their curated entry points. Command paths stay stable even
   when the implementation is split, so refactors remain local.
2. **One responsibility per module.** Each subcommand lives in its own folder
   named after the command, with short support modules inside when needed
   (`collect.rs`, `parse.rs`, `render.rs`, `options.rs`). Reusable parsing,
   models and rules are delegated to `rscluster` crates. Helpers shared by
   sibling commands stay beside those folders; helpers shared across the whole
   feature live at the feature root instead of a catch-all `utils` file.
   Cross-feature CLI flag parsing lives in `util/args.rs`.
3. **Command pattern.** Every feature implements the `Feature` trait (`name`,
   `summary`, `run`, `describe`) and exposes a `static FEATURE`. The feature
   `execute` function parses the first argument and dispatches to the matching
   subcommand; `describe` returns the `LayerCommand` metadata used for `--help`
   and the layer registry, and reuses `summary()` as its description. Help is
   progressive: `xfetch net --help` lists features, a feature help lists its
   commands and a command help lists only that command's usage and options.
4. **Collect → model → render.** Data collection (bounded reads of procfs,
   sysfs, `/etc`, netlink or bounded subprocesses) is separated from parsing
   and from presentation. Commands collect into a small snapshot, build a
   model/DTO through the `rscluster` crate and then render it as text or JSON.
   Parsers and validators are isolated from IO.

Conventions:

- Tests are co-located with the module they exercise in a sibling `tests.rs`
  file declared by `#[cfg(test)] mod tests;`. Inline test modules are not used.
- Help text is separated per level in `help.rs` files: `features/help.rs` for
  the layer, `<feature>/help.rs` for a feature and `<command>/help.rs` for a
  command. Command modules own parsing/dispatch and call their `help.rs`.
- **Code stays free of Markdown.** Feature documentation lives in
  `docs/en/features/<feature>.md` and `docs/es/features/<feature>.md`; no
  `.md` files live under `src/`.
- **One subcommand = one folder with its name.** The command folder contains
  `mod.rs` plus its support modules; the module façade stays at the feature or
  group level.
- Limits and constants live in the module that owns them.
- `main.rs`, `layer.rs`, `registry.rs` and `feature.rs` stay thin; feature code
  does not edit them for a normal command.
- `util/` is itself split by concern (`args`, `fs`, `process`, `format`, ...)
  and re-exported through a façade, so call sites still use `util::is_help`,
  `util::parse_json_args` and similar paths.
- Network commands are read-only and local by default; any active probe is an
  explicit, documented, bounded opt-in. Secrets and sensitive network
  identifiers are not printed by default.

This is not a ports-and-adapters or clean-architecture setup: there is no
domain/application/infrastructure layering inside the layer crate. It is a
**feature-first modular monolith with module façades and explicit command
dispatch**, with reusable logic in external `rscluster` crates and code and
feature documentation kept in separate trees.
