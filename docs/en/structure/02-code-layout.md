# Code layout

[Structure index](../structure.md) · [Español](../../es/structure/02-code-layout.md)

## Repository layout

```text
net/
├── Cargo.toml
├── Cargo.lock
├── xfetch-layer.json
├── index.json
├── xfetch-artifacts.json
├── README.md
├── CHANGELOG.md
├── CONTRIBUTING.md
├── CODE_OF_CONDUCT.md
├── SECURITY.md
├── LICENSE
├── .gitignore
├── .github/workflows/
│   ├── ci.yml
│   ├── security.yml
│   └── native-artifacts.yml
├── scripts/
│   ├── generate_catalog.py
│   ├── ci.sh
│   └── native-artifacts.sh
├── docs/
│   ├── README.md
│   ├── en/
│   │   ├── 01-overview.md
│   │   ├── 02-usage.md
│   │   ├── 03-feature-contracts.md
│   │   ├── 04-development.md
│   │   ├── 05-testing.md
│   │   ├── 06-release.md
│   │   ├── 07-troubleshooting.md
│   │   ├── structure.md
│   │   ├── features/
│   │   │   └── <feature>.md
│   │   └── structure/
│   │       ├── 01-architecture.md
│   │       ├── 02-code-layout.md
│   │       ├── 03-layer-and-release.md
│   │       ├── 04-development.md
│   │       └── 05-candidates-and-boundaries.md
│   └── es/
│       ├── 01-vision-general.md
│       ├── 02-uso.md
│       ├── 03-contratos-de-features.md
│       ├── 04-desarrollo.md
│       ├── 05-pruebas.md
│       ├── 06-publicacion.md
│       ├── 07-solucion-de-problemas.md
│       ├── estructura.md
│       ├── features/
│       │   └── <feature>.md
│       └── structure/
│           ├── 01-architecture.md
│           ├── 02-code-layout.md
│           ├── 03-layer-and-release.md
│           ├── 04-development.md
│           └── 05-candidates-and-boundaries.md
└── src/
    ├── main.rs
    └── features/
        ├── mod.rs
        ├── feature.rs
        ├── layer.rs
        ├── layer/
        │   └── tests.rs
        ├── registry.rs
        ├── help.rs
        ├── util/
        │   ├── mod.rs
        │   ├── args.rs
        │   ├── fs.rs
        │   ├── process.rs
        │   └── ...
        └── <feature>/
            ├── mod.rs
            ├── help.rs
            ├── tests.rs
            ├── <helper>.rs
            └── <subcommand>/
                ├── mod.rs
                ├── help.rs
                ├── tests.rs
                └── <support>.rs
```

The feature list under `src/features/` and `docs/<lang>/features/` is created
as features are implemented. No feature slice exists yet; the initial set is
selected from [Candidates and boundaries](05-candidates-and-boundaries.md).

### `src/main.rs`

The entry point only calls `features::run()`. It contains no protocol,
argument parsing or feature logic.

### `src/features/`

`src/features/mod.rs` is the single layer export. The `declare_features!` macro
declares the feature modules and builds the registry from one list.

- `feature.rs` defines the internal `Feature` trait: `name`, `summary`, `run`
  and `describe`.
- `layer.rs` reads `LayerRequest`, handles `command`, `describe`, `pre_fetch`
  and `post_render`, dispatches features, owns the top-level help and writes
  one `LayerResponse`.
- `registry.rs` resolves a feature by name.

Each feature is a folder with its own module tree and `help.rs`; when a module
has tests, they live in a sibling `tests.rs`. A feature `mod.rs` owns the
`Feature` implementation, command dispatch and feature-level help; each command
module keeps its own argument parsing, text output, command `help.rs` and
optional sibling `tests.rs`. Feature documentation is not stored under `src/`;
it lives in `docs/en/features/<feature>.md` and `docs/es/features/<feature>.md`
with the full morphology of every command.

Help is progressive: `features/help.rs` renders the top-level feature list,
`<feature>/help.rs` renders the feature commands and `<command>/help.rs`
renders only that command's synopsis and options. `layer.rs` and feature
`mod.rs` files dispatch to the matching help module.

A feature with several related subcommands should group them the way `dev`
groups `review`: one folder per subcommand, group helpers at the group root,
and a feature-wide helper file only when several subfeatures share it.
Output-heavy commands split collection, modeling and rendering so tests can
exercise parsers and rules without touching the host network state.

## The `rscluster` boundary

The layer crate contains no reusable network knowledge that belongs in a
library. The split is:

| Territory | Owns |
| --- | --- |
| `rscluster/<crate>` repository | Pure models, snapshot parsers, address/CIDR helpers, review rules, configuration parsers, protocol constants, report schemas and renderers |
| `xfetch-layers/net` | Protocol handling, CLI parsing, feature dispatch, progressive help, bounded IO orchestration, layer-specific formatting and integration with xfetch |

`rscluster` crates never depend on `xfetch-layer-api`, on xfetch or on the
`net` layer. The layer depends on them by version from crates.io. Local
multi-repo work uses an ignored `.cargo/config.toml` path patch. Each
`rscluster` crate is a complete repository with its own `Cargo.toml`, tests,
README, license, changelog and CI.

## Current features

| Module | Command | Purpose | Reference |
| --- | --- | --- | --- |
| `summary/` | `xfetch net summary` | Consolidated local network snapshot | [summary](../features/summary.md) |
| `interfaces/` | `xfetch net interfaces` | Interfaces, addresses and link state | [interfaces](../features/interfaces.md) |
| `routes/` | `xfetch net routes` | IPv4/IPv6 routing tables and defaults | [routes](../features/routes.md) |
| `neighbors/` | `xfetch net neighbors` | ARP and NDP neighbor cache | [neighbors](../features/neighbors.md) |
| `ports/` | `xfetch net ports` | Listening sockets and connections | [ports](../features/ports.md) |
| `dns/` | `xfetch net dns` | Resolvers, hosts overrides and DNS query | [dns](../features/dns.md) |
| `traffic/` | `xfetch net traffic` | Interface traffic counters and rates | [traffic](../features/traffic.md) |
| `firewall/` | `xfetch net firewall` | Read-only local firewall state | [firewall](../features/firewall.md) |
| `wireless/` | `xfetch net wireless` | Local wireless link state | [wireless](../features/wireless.md) |
| `review/` | `xfetch net review` | Rule-based review of local state | [review](../features/review.md) |
| `probe/` | `xfetch net probe` | Explicit bounded resolution/TCP probe | [probe](../features/probe.md) |
| `report/` | `xfetch net report` | Versioned local snapshot report | [report](../features/report.md) |

The three feature groups with subcommands are `dns` (`resolvers`, `hosts`,
`query`) and `review` (`listeners`, `config`, `hygiene`, `all`); each
subcommand has its own folder with `mod.rs` and `help.rs`.
