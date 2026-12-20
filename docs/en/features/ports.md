# ports

```bash
xfetch net ports [--listening] [--tcp|--udp] [--process] [--json]
```

Lists local TCP/UDP sockets: listening sockets and established connections.
Listening sockets are sorted first.

Options: `--listening`, `--tcp`, `--udp`, `--process` (best-effort pid/process
lookup: `/proc` fd scan on Linux, process table on Windows, `netstat -anv`
`process:pid` column on macOS), `--json`, `-h`/`--help`.

JSON fields: `transport`, `family`, `local`, `remote`, `state`, `listening`,
`uid`, `inode`, `pid`, `process`.

## Notes

`--process` is best effort: reading `/proc/<pid>/fd` on Linux may be denied
without privileges, protected Windows processes may be skipped and the macOS
`netstat -anv` column may omit rows, so `pid` and `process` can be `-` in text
or `null` in JSON while the socket list is still returned. The command does not
fail in that case. On macOS, `netstat` truncates long scoped IPv6 endpoints in
its fixed-width columns, so rows with unparseable endpoints are skipped.
