# report

```bash
xfetch net report [--show-ssid] [--json]
```

Construye un reporte de snapshot local versionado (`schema_version: 1`). La
forma texto imprime conteos por sección; `--json` imprime el snapshot completo.
Los SSID se redactan salvo que se pase `--show-ssid`.

Forma JSON: `{ "schema_version": 1, "snapshot": { "interfaces", "routes",
"neighbors", "sockets", "dns": { "config", "hosts" }, "traffic", "firewall",
"wireless", "notes" } }`.

## Notas

`snapshot.notes` registra fallos de recolectores para que los reportes parciales
sean explícitos. El estado del firewall puede ser ilegible sin privilegios y los
SSID quedan redactados salvo que se pase `--show-ssid`.
