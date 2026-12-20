# traffic

```bash
xfetch net traffic [--sample-ms N] [--json]
```

Shows per-interface counters (`rx`/`tx` bytes, packets, errors, drops). With
`--sample-ms`, takes two samples and computes per-second rates.

Options: `--sample-ms <N>` between 100 and 10000, `--json`, `-h`/`--help`.

JSON fields without sampling: `interface`, `rx_bytes`, `rx_packets`,
`rx_errors`, `rx_dropped`, `tx_bytes`, `tx_packets`, `tx_errors`, `tx_dropped`.
With sampling: `interface`, `elapsed_ms`, `rx_bytes_per_sec`, `tx_bytes_per_sec`,
`rx_packets_per_sec`, `tx_packets_per_sec`.

## Notes

Counters come from Linux procfs, Windows adapter statistics or macOS
`netstat -inb`. macOS does not report dropped packets separately, so the drop
counters are `0` there.
