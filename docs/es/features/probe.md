# probe

```bash
xfetch net probe <host> [--tcp PORT] [--timeout-ms N] [--json]
```

Sondeo activo explícito. Resuelve el host y, con `--tcp`, intenta una conexión
TCP acotada a cada dirección resuelta. Sin `--tcp` solo resuelve. El exit code es
`0` si tiene éxito y `1` si fallan todos los intentos TCP.

Opciones: `--tcp <port>` (1–65535), `--timeout-ms <N>` (1–60000, default 2000),
`--json`, `-h`/`--help`.

Campos JSON: `host`, `port`, `timeout_ms`, `success`, `resolved`, `attempts`
(`address`, `connected`, `elapsed_ms`, `error`).

## Notas

- Sin `--tcp`, el comando solo resuelve el host y sale con `0` cuando resuelve
  al menos una dirección.
- Con `--tcp`, cada dirección resuelta se intenta con el timeout acotado. Si
  todos los intentos fallan (por ejemplo `Connection refused`), el reporte tiene
  `success: false` y el comando sale con `1`; el éxito parcial sale con `0`.
- Errores de resolución y argumentos inválidos salen con `2`.
