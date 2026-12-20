# ports

```bash
xfetch net ports [--listening] [--tcp|--udp] [--process] [--json]
```

Lista sockets TCP/UDP locales: sockets en escucha y conexiones establecidas.
Los sockets en escucha se ordenan primero.

Opciones: `--listening`, `--tcp`, `--udp`, `--process` (búsqueda best-effort de
pid/proceso: escaneo de fds en `/proc` en Linux, tabla de procesos en Windows,
columna `process:pid` de `netstat -anv` en macOS), `--json`, `-h`/`--help`.

Campos JSON: `transport`, `family`, `local`, `remote`, `state`, `listening`,
`uid`, `inode`, `pid`, `process`.

## Notas

`--process` es best effort: leer `/proc/<pid>/fd` en Linux puede estar denegado
sin privilegios, los procesos protegidos de Windows pueden omitirse y la columna
de `netstat -anv` en macOS puede omitir filas, así que `pid` y `process` pueden
ser `-` en texto o `null` en JSON mientras la lista de sockets se devuelve
igual. El comando no falla en ese caso. En macOS, `netstat` trunca endpoints
IPv6 largos con scope en sus columnas de ancho fijo, por lo que las filas con
endpoints no parseables se omiten.
