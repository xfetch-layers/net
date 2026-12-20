# review

```bash
xfetch net review [listeners|config|hygiene|all] [--json]
```

Runs rule-based review over a local snapshot. `all` is the default and includes
firewall/collector notes. Findings exit with code `2`.

Subcommands:

- `listeners`: public binds (`NET-LISTEN-001`), privileged ports
  (`NET-LISTEN-002`) and multi-address listeners (`NET-LISTEN-003`).
- `config`: default routes (`NET-CONFIG-001`, `NET-CONFIG-002`), resolvers
  (`NET-CONFIG-003`), addressless up interfaces (`NET-CONFIG-004`) and
  promiscuous interfaces (`NET-CONFIG-005`).
- `hygiene`: duplicate neighbor IP/MAC mappings (`NET-HYG-001`, `NET-HYG-002`)
  and incomplete/failed neighbors (`NET-HYG-003`).
- `all`: all checks plus `NET-REVIEW-001` and `NET-REVIEW-002`.

JSON shape: `{ "scope": "all", "count": 2, "diagnostics": [{ "code",
"severity", "category", "message", "target" }] }`.

## Notes

- Any diagnostic causes exit code `2`, including `info` severity findings. A
  clean run prints `no findings` and exits `0`.
- `all` adds `NET-REVIEW-001` when firewall state is not fully readable and
  `NET-REVIEW-002` for each collector note stored in `Snapshot.notes`.
- `listeners`, `config` and `hygiene` each run only their own rule set.
