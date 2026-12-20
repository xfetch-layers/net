# review

```bash
xfetch net review [listeners|config|hygiene|all] [--json]
```

Ejecuta revisión por reglas sobre un snapshot local. `all` es el default e
incluye notas de firewall/recolectores. Los hallazgos salen con código `2`.

Subcomandos:

- `listeners`: binds públicos (`NET-LISTEN-001`), puertos privilegiados
  (`NET-LISTEN-002`) y listeners en múltiples direcciones (`NET-LISTEN-003`).
- `config`: rutas por defecto (`NET-CONFIG-001`, `NET-CONFIG-002`), resolvers
  (`NET-CONFIG-003`), interfaces up sin direcciones (`NET-CONFIG-004`) e
  interfaces en modo promiscuo (`NET-CONFIG-005`).
- `hygiene`: mapeos duplicados IP/MAC de vecinos (`NET-HYG-001`,
  `NET-HYG-002`) y vecinos incompletos/fallidos (`NET-HYG-003`).
- `all`: todas las comprobaciones más `NET-REVIEW-001` y `NET-REVIEW-002`.

Forma JSON: `{ "scope": "all", "count": 2, "diagnostics": [{ "code",
"severity", "category", "message", "target" }] }`.

## Notas

- Cualquier diagnóstico produce exit code `2`, incluidos los hallazgos de
  severidad `info`. Una corrida limpia imprime `no findings` y sale con `0`.
- `all` agrega `NET-REVIEW-001` cuando el estado del firewall no es totalmente
  legible y `NET-REVIEW-002` por cada nota de recolector guardada en
  `Snapshot.notes`.
- `listeners`, `config` y `hygiene` ejecutan solo su propio conjunto de reglas.
