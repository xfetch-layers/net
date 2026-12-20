# interfaces

```bash
xfetch net interfaces [--all] [--json]
```

Lista interfaces con tipo (`loopback`, `ethernet`, `wireless`, `bridge`, `tun`,
`veth`, `docker`), estado, MAC, MTU, velocidad, direcciones y flags. Loopback se
oculta por defecto.

Opciones: `--all`, `--json`, `-h`/`--help`.

Campos JSON: `name`, `index`, `kind`, `state`, `mac`, `mtu`, `flags`,
`speed_mbps`, `addresses` (strings CIDR).
