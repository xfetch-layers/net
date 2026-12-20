# summary

```bash
xfetch net summary [--json]
```

Consolida interfaces, rutas por defecto, resolvers DNS, vecinos, sockets,
enlaces wireless y estado de firewall en un snapshot local.

Opciones: `--json`, `-h`/`--help`.

Forma JSON:

```json
{
  "interfaces": { "count": 3, "up": 2, "ipv4_addresses": 2, "ipv6_addresses": 2 },
  "default_routes": [],
  "dns": { "resolvers": ["192.168.1.1"], "search": [] },
  "neighbors": 2,
  "sockets": { "listening": 10, "established": 6, "total": 16 },
  "wireless": 1,
  "firewall": { "backend": "nftables", "readable": true, "rule_count": 2 },
  "notes": []
}
```

El hook opcional `post_render` agrega una línea compacta con conteos de
interfaces, ruta por defecto, DNS, vecinos y sockets.

## Notas

Los fallos de recolectores (archivos ilegibles, herramientas ausentes, fuentes
no soportadas en la plataforma) se listan en `notes` y se cuentan en la salida de
texto en lugar de abortar el snapshot.
