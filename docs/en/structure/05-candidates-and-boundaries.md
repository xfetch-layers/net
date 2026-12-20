# Candidates and boundaries

[Structure index](../structure.md) · [Español](../../es/structure/05-candidates-and-boundaries.md)

## Candidate local network monitoring features

Read-only, local-first additions that fit the `net` layer and do **not**
overlap the `dev`, `git` or `security` layers. They keep the feature contract
(`--help`, `--json` where structured, bounded IO, local by default, no secret
output) and exit with code `2` on invalid input or review findings. Active
probes are separate, explicit and opt-in.

| Candidate | Command | Why it fits |
| --- | --- | --- |
| Summary | `xfetch net summary [--json]` | Consolidate interface, address, route, DNS, neighbor and listening-socket state into one snapshot; optional `post_render` hook appends a compact line. |
| Interfaces | `xfetch net interfaces [--json] [--all]` | Enumerate links: name, kind (loopback, ethernet, wireless, bridge, tun, veth, docker), operstate, MTU, MAC, IPv4/IPv6 CIDRs and flags. |
| Routes | `xfetch net routes [--json] [--family ipv4\|ipv6]` | Show routing tables, default gateways, metrics and devices; detect multiple or missing defaults. |
| Neighbors | `xfetch net neighbors [--json] [--family ipv4\|ipv6]` | Read ARP/NDP caches: IP, MAC, state, interface; flag duplicate or conflicted entries. |
| Ports / sockets | `xfetch net ports [--listening] [--tcp\|--udp] [--process] [--json]` | List local listening sockets and established connections with address, state, pid/process when permitted. |
| DNS | `xfetch net dns resolvers\|hosts [--json]` and `xfetch net dns query <name> [--type ...]` | Parse resolver configuration and hosts overrides offline; `query` performs one explicit bounded DNS lookup. |
| Traffic | `xfetch net traffic [--json] [--sample-ms N]` | Interface counters (rx/tx bytes, packets, errors, drops) from procfs/sysfs; optional two-sample rate. |
| Firewall | `xfetch net firewall [--json] [--rules]` | Read-only local firewall state (nftables, iptables, ufw, firewalld), default policies, rule counts and rules where readable. |
| Wireless | `xfetch net wireless [--json]` | Local Wi-Fi link state (interface, signal, quality, bitrate, channel) with SSID redacted by default. |
| Review | `xfetch net review [listeners\|config\|hygiene\|all] [--json]` | Rule-based local review over snapshots: public binds, multiple defaults, duplicate neighbors, promiscuous links, missing DNS, suspicious listener set. |
| Probe (active) | `xfetch net probe <host> [--tcp PORT] [--timeout-ms N] [--json]` | Explicit, bounded connectivity check; never default, never from hooks. |
| Report / snapshot | `xfetch net report [--json]` | Versioned local snapshot schema for saving and comparing network state over time. |

The optional `post_render` hook can append one compact network line (for
example interface count, default route and listening socket count), mirroring
how `dev` appends line counts. It must stay read-only and bounded.

## Candidate `rscluster` libraries

Reusable logic is published as complete repositories under `rscluster` and
consumed by version, never copied into the layer:

| Responsibility | Why a separate crate |
| --- | --- |
| Snapshot model and parsers | Portable structs plus parsers for `/proc/net/*`, `/sys/class/net`, netlink dumps and captured fixtures. |
| Interfaces, addresses and CIDR helpers | Address classification, family handling, prefix math and interface-kind detection. |
| Route and neighbor models | Route/ARP/NDP entries, conflict detection and default-route analysis. |
| Socket table parsing | Parse TCP/UDP/UNIX socket tables and map inodes to processes without xfetch dependencies. |
| Resolver and hosts parsing | Parse `/etc/resolv.conf`, `/etc/hosts` and search-domain rules; pure validation. |
| Traffic counters and rates | Counter deltas, wrap handling and rate math for interface statistics. |
| Review rules | Pure rule engine over snapshots producing structured diagnostics and exit semantics. |
| Report schema and rendering | Versioned snapshot schema, JSON model and text renderers shared by features. |

Create a crate only when it has a cohesive reusable surface, and give it its
own tests, README, license, changelog, CI and release cycle.

## Boundary with other layers and scope

- **`dev`**: developer workflow, project, tools and document review. `net` does
  not review documents or project manifests.
- **`git`**: Git state and repository checks. `net` does not read Git state.
- **`security`**: security inventory, OpenSSH signing/verification, hashing,
  manifest generation, secret scanning and SSH key handling. `net` must not hash
  or sign artifacts, expose secrets or collect security metadata.
- **Deliberately excluded from `net` by default**: external internet scanning
  or mass host discovery, packet capture or traffic interception, credential or
  payload extraction, changing addresses/routes/firewall rules, MITM or ARP
  spoofing, and any operation that requires root or raw sockets without an
  explicit separate design.
- **Local-first rule**: passive reads of local kernel/interface state are the
  default. Active probes are explicit opt-in commands with timeouts, bounded
  output and clear documentation. Hooks remain read-only or passive.
