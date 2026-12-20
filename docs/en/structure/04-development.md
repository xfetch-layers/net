# Development

[Structure index](../structure.md) · [Español](../../es/structure/04-development.md)

## Adding a feature

1. Create `src/features/<name>/mod.rs` with its `Feature` implementation and
   `static FEATURE` plus a feature `help.rs` and, when it has tests, a sibling
   `tests.rs`. If the feature has subcommands, create one folder per subcommand
   named after it (`<subcommand>/mod.rs`) with its own `help.rs` and optional
   `tests.rs`.
2. Add `<name>` to `declare_features!` in `src/features/mod.rs`.
3. Add its feature reference in `docs/en/features/<name>.md` and
   `docs/es/features/<name>.md` with the full command morphology, and link it
   from `README.md`, `docs/README.md` and the structure guides.
4. Add tests.
5. Run `bash scripts/ci.sh`.

Do not edit `src/main.rs`, `src/features/layer.rs` or
`src/features/registry.rs` for a normal command feature. Do not add a new
catalog entry and do not split the feature into another repository unless it
stops being a local network monitoring feature.

## Feature contracts

Every feature should:

- accept `-h`/`--help` at feature and command level with progressive help
  (feature list → feature commands → command options) rendered from each level's
  `help.rs`;
- support `--json` when it produces structured data;
- print human-readable text by default;
- keep stdout for the result and stderr for diagnostics;
- return a non-zero exit code for invalid input when it is a validator; review
  features exit with code `2` when findings or invalid input are reported;
- bound file reads, line counts, snapshot sizes and subprocess output;
- stay local and read-only by default; a command that touches the network
  actively (DNS query, probe, ping-like checks) must be explicit, documented,
  bounded by timeout and never run by default or from a hook;
- not require root by default; when a source is unreadable, degrade gracefully
  and report the limitation instead of failing silently or escalating;
- not print secrets or sensitive values by default (Wi-Fi passphrases, keys,
  tokens, DHCP leases, packet payloads, private paths); redact sensitive fields
  such as SSIDs unless an explicit opt-in flag is documented;
- keep platform-specific parsing (`cfg(target_os = ...)`) at platform edges,
  with portable models and tests based on captured fixtures.

## Validation

```bash
bash scripts/ci.sh
```

It runs:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json
python3 -m json.tool xfetch-artifacts.json
```

## Local install

```bash
cargo build
xfetch layer install .
xfetch net summary
```

The direct path uses the working tree. A catalog install by name uses the
central routing catalog and only sees committed repository content.

## Dependency model

`Cargo.toml` declares published versions:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
serde_json = "1"
```

Reusable network logic comes from the `rscluster/netsrs` crate. During the
local experimental phase the layer points at the local checkout; once `netsrs`
is published it moves to a version-only dependency:

```toml
[dependencies]
netsrs = { path = "../../rscluster/netsrs" }
```

The published dependencies are resolved from crates.io in regular builds and
CI; CI does not apply local patches. During local multi-repo development, an
optional gitignored `.cargo/config.toml` can point Cargo at local checkouts
when testing unpublished changes:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../../xfetch-cli/api/crates/layer-api" }
<crate> = { path = "../../rscluster/<crate>" }
```

Keep that file local and gitignored; remove it or revert to registry resolution
before publishing or pushing.

## Working with `rscluster` crates

1. Create the crate as a complete repository under `rscluster/<crate>` with
   `Cargo.toml`, `src/`, tests, `README.md`, `LICENSE`, `CHANGELOG.md` and CI.
2. Keep it independent from xfetch, the layer and the net CLI; it exposes
   models, parsers, rules or renderers with its own tests and fixtures.
3. Release it independently on crates.io with its own version.
4. Bump the version-only dependency in the layer's `Cargo.toml`.
5. Use a local `.cargo/config.toml` patch only while iterating on unpublished
   changes.
