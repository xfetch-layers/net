# wireless

```bash
xfetch net wireless [--show-ssid] [--json]
```

Shows local wireless link state: status, link quality, signal, noise, channel,
tx power, counters and SSID. SSIDs are shown as `<redacted>` unless
`--show-ssid` is given.

Options: `--show-ssid`, `--json`, `-h`/`--help`.

JSON fields: `interface`, `status`, `link_quality`, `signal_level_dbm`,
`noise_level_dbm`, `discarded_packets`, `missed_beacons`, `ssid`, `channel`,
`tx_power_dbm`.

## Notes

SSIDs are redacted by default because they can identify a private network; pass
`--show-ssid` only when needed. Missing `iw` or `/proc/net/wireless` yields an
empty list rather than a failure. On macOS, Wi-Fi devices and link state come
from `networksetup` hardware ports and `ipconfig getsummary` (with a
`networksetup -getairportnetwork` SSID fallback); macOS may redact the SSID for
privacy, and channel, signal, noise and link quality stay `null` without a slow
or privileged source.
