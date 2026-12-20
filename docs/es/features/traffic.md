# traffic

```bash
xfetch net traffic [--sample-ms N] [--json]
```

Muestra contadores por interfaz (`rx`/`tx` bytes, paquetes, errores, drops). Con
`--sample-ms` toma dos muestras y calcula tasas por segundo.

Opciones: `--sample-ms <N>` entre 100 y 10000, `--json`, `-h`/`--help`.

Campos JSON sin muestreo: `interface`, `rx_bytes`, `rx_packets`, `rx_errors`,
`rx_dropped`, `tx_bytes`, `tx_packets`, `tx_errors`, `tx_dropped`. Con muestreo:
`interface`, `elapsed_ms`, `rx_bytes_per_sec`, `tx_bytes_per_sec`,
`rx_packets_per_sec`, `tx_packets_per_sec`.

## Notas

Los contadores vienen de procfs en Linux, de las estadísticas de adaptadores en
Windows o de `netstat -inb` en macOS. macOS no informa paquetes descartados por
separado, así que allí los contadores de descarte son `0`.
