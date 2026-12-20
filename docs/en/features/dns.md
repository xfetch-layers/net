# dns

```bash
xfetch net dns [resolvers|hosts|query]
xfetch net dns resolvers [--json]
xfetch net dns hosts [--json]
xfetch net dns query <name> [--type A|AAAA|CNAME|MX|NS|PTR|TXT] [--timeout-ms N] [--json]
```

- `resolvers` (default): configured resolvers, search domains and options.
  Linux reads `/etc/resolv.conf`; Windows queries DnsClient settings; macOS
  parses `scutil --dns` and falls back to `/etc/resolv.conf`.
- `hosts`: parsed `/etc/hosts` entries on Linux and macOS, and the Windows
  hosts file on Windows.
- `query`: one explicit DNS UDP query against the first configured resolver.
  Timeout is 1–60000 ms, default 2000. This is an active network operation.

JSON shapes: resolver config (`resolvers`, `search`, `options`), hosts entries
(`address`, `names`), query result (`name`, `resolver`, `record_type`, `rcode`,
`elapsed_ms`, `records`).

## Notes

- `dns query` is an explicit active network operation against the first
  configured resolver; it never runs from snapshot collection or hooks.
- A successful DNS exchange exits `0` even when the rcode is non-zero (for
  example `NXDOMAIN`) or no records are returned. Resolver, timeout or invalid
  argument errors exit `2`.
