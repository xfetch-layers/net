# report

```bash
xfetch net report [--show-ssid] [--json]
```

Builds a versioned local snapshot report (`schema_version: 1`). The text form
prints section counts; `--json` prints the full snapshot. SSIDs are redacted
unless `--show-ssid` is given.

JSON shape: `{ "schema_version": 1, "snapshot": { "interfaces", "routes",
"neighbors", "sockets", "dns": { "config", "hosts" }, "traffic", "firewall",
"wireless", "notes" } }`.

## Notes

`snapshot.notes` records collector failures so partial reports are explicit.
Firewall state can be unreadable without privileges and SSIDs stay redacted
unless `--show-ssid` is given.
