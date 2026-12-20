# ports

```bash
xfetch net ports [--listening] [--tcp|--udp] [--process] [--json]
```

Lista sockets TCP/UDP locales: sockets en escucha y conexiones establecidas.
Los sockets en escucha se ordenan primero.

Opciones: `--listening`, `--tcp`, `--udp`, `--process` (escaneo best-effort de
fds en `/proc` para pid/proceso), `--json`, `-h`/`--help`.

Campos JSON: `transport`, `family`, `local`, `remote`, `state`, `listening`,
`uid`, `inode`, `pid`, `process`.

## Notas

`--process` es best effort: leer `/proc/<pid>/fd` puede estar denegado sin
privilegios, así que `pid` y `process` pueden ser `-` en texto o `null` en JSON
mientras la lista de sockets se devuelve igual. El comando no falla en ese caso.
