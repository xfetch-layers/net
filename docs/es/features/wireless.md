# wireless

```bash
xfetch net wireless [--show-ssid] [--json]
```

Muestra estado del enlace wireless local: status, calidad, señal, ruido, canal,
tx power, contadores y SSID. Los SSID se muestran como `<redacted>` salvo que se
pase `--show-ssid`.

Opciones: `--show-ssid`, `--json`, `-h`/`--help`.

Campos JSON: `interface`, `status`, `link_quality`, `signal_level_dbm`,
`noise_level_dbm`, `discarded_packets`, `missed_beacons`, `ssid`, `channel`,
`tx_power_dbm`.

## Notas

Los SSID se redactan por defecto porque pueden identificar una red privada;
pasá `--show-ssid` solo cuando haga falta. Si falta `iw` o `/proc/net/wireless`
se obtiene una lista vacía en lugar de un error. En macOS, los dispositivos
Wi-Fi y el estado del enlace vienen de los hardware ports de `networksetup` y de
`ipconfig getsummary` (con respaldo `networksetup -getairportnetwork` para el
SSID); macOS puede redactar el SSID por privacidad y canal, señal, ruido y
calidad quedan en `null` sin una fuente lenta o privilegiada.
