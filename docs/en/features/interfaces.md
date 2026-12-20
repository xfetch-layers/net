# interfaces

```bash
xfetch net interfaces [--all] [--json]
```

Lists interfaces with kind (`loopback`, `ethernet`, `wireless`, `bridge`, `tun`,
`veth`, `docker`), state, MAC, MTU, speed, addresses and flags. Loopback is
hidden by default.

Options: `--all`, `--json`, `-h`/`--help`.

JSON fields: `name`, `index`, `kind`, `state`, `mac`, `mtu`, `flags`,
`speed_mbps`, `addresses` (CIDR strings).
