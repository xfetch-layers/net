# probe

```bash
xfetch net probe <host> [--tcp PORT] [--timeout-ms N] [--json]
```

Explicit active network probe. Resolves the host and, with `--tcp`, attempts a
bounded TCP connection to each resolved address. Without `--tcp` it only
resolves. Exit code is `0` when successful and `1` when all TCP attempts fail.

Options: `--tcp <port>` (1–65535), `--timeout-ms <N>` (1–60000, default 2000),
`--json`, `-h`/`--help`.

JSON fields: `host`, `port`, `timeout_ms`, `success`, `resolved`, `attempts`
(`address`, `connected`, `elapsed_ms`, `error`).

## Notes

- Without `--tcp`, the command only resolves the host and exits `0` when at
  least one address is resolved.
- With `--tcp`, each resolved address is attempted with the bounded timeout. If
  every attempt fails (for example `Connection refused`), the report has
  `success: false` and the command exits `1`; partial success exits `0`.
- Resolution errors and invalid arguments exit `2`.
