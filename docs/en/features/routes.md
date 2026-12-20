# routes

```bash
xfetch net routes [--family ipv4|ipv6] [--json]
```

Shows IPv4 and IPv6 routing tables, default gateways, devices and metrics.

Options: `--family <name>` (or `--family=<name>`), `--json`, `-h`/`--help`.

JSON fields: `family`, `destination`, `gateway`, `interface`, `metric`,
`scope`, `default`.
