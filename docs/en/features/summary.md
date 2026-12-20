# summary

```bash
xfetch net summary [--json]
```

Consolidates interfaces, default routes, DNS resolvers, neighbors, sockets,
wireless links and firewall state into one local snapshot.

Options: `--json`, `-h`/`--help`.

JSON shape:

```json
{
  "interfaces": { "count": 3, "up": 2, "ipv4_addresses": 2, "ipv6_addresses": 2 },
  "default_routes": [],
  "dns": { "resolvers": ["192.168.1.1"], "search": [] },
  "neighbors": 2,
  "sockets": { "listening": 10, "established": 6, "total": 16 },
  "wireless": 1,
  "firewall": { "backend": "nftables", "readable": true, "rule_count": 2 },
  "notes": []
}
```

The optional `post_render` hook appends a compact line with interface, default
route, DNS, neighbor and socket counts.

## Notes

Collector failures (unreadable files, missing tools, unsupported platform
sources) are listed in `notes` and counted in the text output instead of
aborting the snapshot.
