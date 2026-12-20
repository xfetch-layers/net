# firewall

```bash
xfetch net firewall [--rules] [--json]
```

Read-only local firewall inspection. Detects nftables, iptables, ufw and
firewalld where available and readable; unreadable or missing backends are
reported in `note`.

Options: `--rules` (include parsed rule lines), `--json`, `-h`/`--help`.

JSON fields: `backend`, `readable`, `rule_count`, `note`, `policies`
(`table`, `chain`, `verdict`), `rules` (`table`, `chain`, `action`,
`description`).

## Notes

- Detection tries `nft list ruleset`, then `iptables-save`, then local ufw and
  firewalld configuration files.
- These sources commonly require root. When unreadable or absent, output shows
  `readable: no` and a `note`; if no backend can be identified the backend is
  `unknown`. The layer never escalates privileges.
- `rule_count` is reported even when `--rules` is not passed; the `rules` array
  is only populated in JSON when `--rules` is used.
