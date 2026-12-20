# firewall

```bash
xfetch net firewall [--rules] [--json]
```

Read-only local firewall inspection. On Linux it detects nftables, iptables,
ufw and firewalld; Windows reports `windows-firewall`; macOS reports
`macos-firewall` with Application Firewall state and PF rules where readable.
Unreadable or missing backends are reported in `note`.

Options: `--rules` (include parsed rule lines), `--json`, `-h`/`--help`.

JSON fields: `backend`, `readable`, `rule_count`, `note`, `policies`
(`table`, `chain`, `verdict`), `rules` (`table`, `chain`, `action`,
`description`).

## Notes

- Linux detection tries `nft list ruleset`, then `iptables-save`, then local
  ufw and firewalld configuration files.
- Windows reports `windows-firewall` profiles and rule counts. macOS reports
  `macos-firewall` with `socketfilterfw` Application Firewall global/stealth
  policies and app rules (no privileges required), and adds PF policies/rules
  from `pfctl` when readable.
- These sources commonly require root (`nft`, `iptables-save`, `pfctl`). When
  unreadable or absent, output shows `readable: no` and a `note`; if no backend
  can be identified the backend is `unknown`. The layer never escalates
  privileges.
- `rule_count` is reported even when `--rules` is not passed; the `rules` array
  is only populated in JSON when `--rules` is used.
