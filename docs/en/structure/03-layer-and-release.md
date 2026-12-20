# Layer and release

[Structure index](../structure.md) · [Español](../../es/structure/03-layer-and-release.md)

## Layer manifest

`xfetch-layer.json` at the repository root (planned values; follow the version
that matches `Cargo.toml` and `index.json` when the crate is created):

```json
{
  "manifest_version": 1,
  "name": "net",
  "version": "0.1.0",
  "description": "Local network monitoring toolkit for xfetch",
  "kind": "layer",
  "runtime": "native",
  "entry": "run",
  "sdk_version": "0.3.3",
  "min_xfetch_version": "1.0.5",
  "limits": {
    "timeout_ms": 30000,
    "memory_mb": 64,
    "output_kb": 128,
    "host_call_kb": 64
  }
}
```

The directory name, manifest name, install name and binary name all use `net`:

```text
xfetch-layer-net
```

## Catalog entry

`index.json` contains exactly one entry:

```json
{
  "schema_version": 1,
  "catalog_version": "0.1.0",
  "entries": [
    {
      "name": "net",
      "description": "Local network monitoring toolkit for xfetch",
      "version": "0.1.0",
      "kind": "layer",
      "runtime": "native",
      "path": ".",
      "install": "net",
      "sdk_version": "0.3.3",
      "min_xfetch_version": "1.0.5"
    }
  ]
}
```

`path` is `.` because the repository root is the layer source. Generate it with
`scripts/generate_catalog.py`; do not edit it by hand:

```bash
python3 scripts/generate_catalog.py
python3 scripts/generate_catalog.py --check
```

The `xfetch-artifacts.json` sidecar at the root lists the prebuilt native
binary URL and SHA-256 per target triple. It is updated by the native-artifacts
workflow on `main`, not edited by hand. During beta the
`.github/workflows/native-artifacts.yml` workflow is fully commented out so
pushing to `main` does not build or publish prebuilt artifacts; installs build
from source until the workflow is re-enabled.

## Release

1. Bump `version` in `Cargo.toml` and `xfetch-layer.json`.
2. Update `CHANGELOG.md`.
3. Regenerate `index.json`.
4. Run `bash scripts/ci.sh`.
5. Push or merge to `main`; the `Native artifacts` workflow tests, tags
   `vX.Y.Z`, builds the supported targets, publishes the release assets and
   updates `xfetch-artifacts.json`.
6. Verify Git cleanliness and the release tag with `xfetch git release
   <version>`.
7. Ensure the `net` route is registered in
   `xfetch-layers/catalog/index.json` with the next priority, and validate it
   with `python3 scripts/validate.py`. Until the route exists, local use is
   `xfetch layer install ./xfetch-layers/net` or `--repo`.

## `rscluster` dependencies

Reusable network logic lives in external repositories under the
[`rscluster`](https://github.com/rscluster) organization. Each crate is
published independently on crates.io, with its own version, tests, README,
license, changelog and CI. Production and released builds declare it as a
version-only dependency (`netsrs = "0.1.0"`) and neither vendor nor publish it.

During local multi-repo development, an ignored `.cargo/config.toml` path patch
may temporarily point at a workspace checkout; the path depends on your
workspace layout (for example `../path/to/netsrs`). Never commit local paths:
production, CI and catalog releases must resolve the crate from crates.io. See
[Development](04-development.md).
