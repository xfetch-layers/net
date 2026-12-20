# neighbors

```bash
xfetch net neighbors [--family ipv4|ipv6] [--json]
```

Lista entradas de caché de vecinos ARP y NDP con dirección, interfaz, MAC y
estado.

Opciones: `--family <name>` (o `--family=<name>`), `--json`, `-h`/`--help`.

Campos JSON: `family`, `address`, `mac`, `interface`, `state`.
