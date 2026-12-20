# routes

```bash
xfetch net routes [--family ipv4|ipv6] [--json]
```

Muestra tablas de ruteo IPv4 e IPv6, gateways por defecto, dispositivos y
métricas.

Opciones: `--family <name>` (o `--family=<name>`), `--json`, `-h`/`--help`.

Campos JSON: `family`, `destination`, `gateway`, `interface`, `metric`,
`scope`, `default`.
