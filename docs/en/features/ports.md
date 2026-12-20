# ports

```bash
xfetch net ports [--listening] [--tcp|--udp] [--process] [--json]
```

Lists local TCP/UDP sockets: listening sockets and established connections.
Listening sockets are sorted first.

Options: `--listening`, `--tcp`, `--udp`, `--process` (best-effort `/proc` fd
scan for pid/process), `--json`, `-h`/`--help`.

JSON fields: `transport`, `family`, `local`, `remote`, `state`, `listening`,
`uid`, `inode`, `pid`, `process`.

## Notes

`--process` is best effort: reading `/proc/<pid>/fd` may be denied without
privileges, so `pid` and `process` can be `-` in text or `null` in JSON while
the socket list is still returned. The command does not fail in that case.
