# xfetch net layer

[![CI](https://github.com/xfetch-layers/net/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/xfetch-layers/net/actions/workflows/ci.yml)
[![Security](https://github.com/xfetch-layers/net/actions/workflows/security.yml/badge.svg?branch=main)](https://github.com/xfetch-layers/net/actions/workflows/security.yml)
[![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-blue.svg)](https://www.gnu.org/licenses/gpl-3.0.html)

Local network monitoring toolkit for xfetch, packaged as one installable layer.
The reusable logic lives in the external
[`netsrs`](https://crates.io/crates/netsrs) crate
([source](https://github.com/rscluster/netsrs)); this crate owns the layer
protocol, CLI surface, progressive help and JSON/text rendering.

```bash
xfetch layer install ./xfetch-layers/net
xfetch net summary
xfetch net summary --json
xfetch net interfaces --all
xfetch net routes --family ipv4
xfetch net neighbors
xfetch net ports --listening --process
xfetch net dns resolvers
xfetch net dns hosts
xfetch net dns query example.com --type A
xfetch net traffic --sample-ms 500
xfetch net firewall --rules
xfetch net wireless
xfetch net review all
xfetch net probe 127.0.0.1 --tcp 443
xfetch net report --json
```

## Features

| Command | Documentation | Description |
| --- | --- | --- |
| `xfetch net summary [--json]` | [summary](docs/en/features/summary.md) | Consolidated local network snapshot |
| `xfetch net interfaces [--all] [--json]` | [interfaces](docs/en/features/interfaces.md) | Interfaces, addresses and link state |
| `xfetch net routes [--family ...] [--json]` | [routes](docs/en/features/routes.md) | IPv4/IPv6 routing tables and defaults |
| `xfetch net neighbors [--family ...] [--json]` | [neighbors](docs/en/features/neighbors.md) | ARP and NDP neighbor cache |
| `xfetch net ports [--listening] [--tcp\|--udp] [--process] [--json]` | [ports](docs/en/features/ports.md) | Listening sockets and connections |
| `xfetch net dns [resolvers\|hosts\|query]` | [dns](docs/en/features/dns.md) | Resolvers, hosts and explicit DNS query |
| `xfetch net traffic [--sample-ms N] [--json]` | [traffic](docs/en/features/traffic.md) | Traffic counters and per-second rates |
| `xfetch net firewall [--rules] [--json]` | [firewall](docs/en/features/firewall.md) | Read-only local firewall state |
| `xfetch net wireless [--show-ssid] [--json]` | [wireless](docs/en/features/wireless.md) | Local wireless link state |
| `xfetch net review [listeners\|config\|hygiene\|all]` | [review](docs/en/features/review.md) | Rule-based review with exit code 2 on findings |
| `xfetch net probe <host> [--tcp PORT]` | [probe](docs/en/features/probe.md) | Explicit bounded resolution/TCP probe |
| `xfetch net report [--show-ssid] [--json]` | [report](docs/en/features/report.md) | Versioned local snapshot report |

Each feature owns its help:

```bash
xfetch net --help
xfetch net review --help
xfetch net dns query --help
```

Enable the optional `post_render` hook to append a compact network summary to
every fetch:

```json
"layers": [
  { "layer": "net", "hooks": ["post_render"] }
]
```

## Local development

Production and released builds use the published crates.io dependency
(`netsrs = "0.1.0"`). During local multi-repo development, an optional
gitignored `.cargo/config.toml` can temporarily point Cargo at a workspace
checkout of `netsrs`; the relative path is only an example and depends on your
workspace layout (for example `../path/to/netsrs`). Do not commit local paths:
catalog and production releases must resolve `netsrs` from crates.io.

```bash
cargo test
xfetch layer install .
xfetch net summary
```

Prebuilt artifact publishing (`native-artifacts.yml`) is commented out during
beta, so repository installs build from source until it is re-enabled.

## Documentation

- [Documentation index](docs/README.md)
- [Structure model (English)](docs/en/structure.md)
- [Modelo estructural (Español)](docs/es/estructura.md)
- [Feature references (English)](docs/en/features/summary.md)
- [Referencias de features (Español)](docs/es/features/summary.md)

## Notes and limitations

- `review` exits with code `2` when any finding is reported, including `info`
  severity findings; a clean review prints `no findings` and exits `0`.
- `ports --process` is best effort. On Linux `/proc/<pid>/fd` may be unreadable
  without privileges, on Windows protected processes may be skipped and on
  macOS the `netstat -anv` `process:pid` column may omit rows, so sockets still
  list with `pid=- process=-` and the command succeeds.
- `firewall` reports `backend: unknown` (or the detected backend) with
  `readable: no` and a `note` when no source is readable. Linux detects
  nftables, iptables, ufw and firewalld; Windows reports `windows-firewall`;
  macOS reports `macos-firewall` from the Application Firewall and adds PF
  policies/rules when `pfctl` is readable (PF usually requires root). The layer
  never escalates privileges.
- Platform collection is delegated to `netsrs`: Linux uses procfs/sysfs and
  bounded system utilities, Windows uses PowerShell/CIM queries, and macOS uses
  bounded read-only `ifconfig`, `netstat`, `scutil`, `arp`/`ndp`,
  `networksetup`, `ipconfig`, `pfctl` and `socketfilterfw` calls. macOS
  wireless links expose status and SSID when macOS does not redact it; channel,
  signal, noise and link quality stay `null` without a slow or privileged
  source. `traffic` drop counters are `0` on macOS because `netstat -inb` does
  not report drops separately.
- Collector failures are kept in `notes`: `summary` shows a notes count and
  list, `report --json` includes `snapshot.notes`, and `review all` emits
  `NET-REVIEW-001` (firewall unreadable) and `NET-REVIEW-002` (collector note)
  info diagnostics.
- `dns query` and `probe` are explicit active network operations. `dns query`
  exits `0` when the exchange succeeds even if the rcode is non-zero or there
  are no records; `probe` exits `1` when all TCP attempts fail and `0` for a
  resolution-only probe.
- `wireless` and `report` redact SSIDs as `<redacted>` unless `--show-ssid` is
  passed.
- Every command supports `--json` for structured output.

## Security notes

- Native layer: runs unsandboxed with the user's privileges. Inspect the source
  or release checksums before installing.
- Snapshot, review and report commands are read-only and local by default.
- `dns query` and `probe` are explicit active network operations with bounded
  timeouts; they never run from hooks or default collection.
- Wi-Fi SSIDs are redacted unless `--show-ssid` is given.
- Unreadable sources (for example firewall rules without privileges) are
  reported as notes instead of failing silently or escalating.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). For security issues, follow
[SECURITY.md](SECURITY.md).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

GPL-3.0-only. Copyright (C) 2026 xscriptor <x@xscriptor.com>. See
[LICENSE](LICENSE).
