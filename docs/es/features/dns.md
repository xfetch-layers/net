# dns

```bash
xfetch net dns [resolvers|hosts|query]
xfetch net dns resolvers [--json]
xfetch net dns hosts [--json]
xfetch net dns query <name> [--type A|AAAA|CNAME|MX|NS|PTR|TXT] [--timeout-ms N] [--json]
```

- `resolvers` (default): resolvers, dominios de búsqueda y opciones
  configurados. Linux lee `/etc/resolv.conf`; Windows consulta la configuración
  de DnsClient; macOS parsea `scutil --dns` y usa `/etc/resolv.conf` como
  respaldo.
- `hosts`: entradas parseadas de `/etc/hosts` en Linux y macOS, y del archivo
  hosts de Windows en Windows.
- `query`: una consulta DNS UDP explícita contra el primer resolver
  configurado. Timeout de 1–60000 ms, default 2000. Es una operación activa de
  red.

Formas JSON: configuración de resolvers (`resolvers`, `search`, `options`),
entradas de hosts (`address`, `names`), resultado de query (`name`, `resolver`,
`record_type`, `rcode`, `elapsed_ms`, `records`).

## Notas

- `dns query` es una operación activa de red explícita contra el primer resolver
  configurado; nunca corre desde la recolección de snapshot ni desde hooks.
- Un intercambio DNS exitoso sale con `0` aunque el rcode no sea cero (por
  ejemplo `NXDOMAIN`) o no haya registros. Errores de resolver, timeout o
  argumentos inválidos salen con `2`.
