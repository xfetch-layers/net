# firewall

```bash
xfetch net firewall [--rules] [--json]
```

Inspección local read-only del firewall. En Linux detecta nftables, iptables,
ufw y firewalld; Windows informa `windows-firewall`; macOS informa
`macos-firewall` con el estado del Application Firewall y reglas PF cuando son
legibles. Backends ausentes o ilegibles se reportan en `note`.

Opciones: `--rules` (incluye líneas de reglas parseadas), `--json`, `-h`/`--help`.

Campos JSON: `backend`, `readable`, `rule_count`, `note`, `policies`
(`table`, `chain`, `verdict`), `rules` (`table`, `chain`, `action`,
`description`).

## Notas

- La detección en Linux prueba `nft list ruleset`, luego `iptables-save`, luego
  archivos locales de ufw y firewalld.
- Windows informa perfiles y conteo de reglas de `windows-firewall`. macOS
  informa `macos-firewall` con políticas global/stealth y reglas de apps del
  Application Firewall vía `socketfilterfw` (sin privilegios), y agrega
  políticas/reglas PF de `pfctl` cuando son legibles.
- Estas fuentes suelen requerir root (`nft`, `iptables-save`, `pfctl`). Cuando
  no son legibles o no existen, la salida muestra `readable: no` y una `note`;
  si no se identifica backend queda `unknown`. La capa nunca escala
  privilegios.
- `rule_count` se informa aunque no se pase `--rules`; el arreglo `rules` solo
  se completa en JSON cuando se usa `--rules`.
