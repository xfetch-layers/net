# firewall

```bash
xfetch net firewall [--rules] [--json]
```

Inspección local read-only del firewall. Detecta nftables, iptables, ufw y
firewalld cuando están disponibles y son legibles; backends ausentes o ilegibles
se reportan en `note`.

Opciones: `--rules` (incluye líneas de reglas parseadas), `--json`, `-h`/`--help`.

Campos JSON: `backend`, `readable`, `rule_count`, `note`, `policies`
(`table`, `chain`, `verdict`), `rules` (`table`, `chain`, `action`,
`description`).

## Notas

- La detección prueba `nft list ruleset`, luego `iptables-save`, luego archivos
  locales de ufw y firewalld.
- Estas fuentes suelen requerir root. Cuando no son legibles o no existen, la
  salida muestra `readable: no` y una `note`; si no se identifica backend queda
  `unknown`. La capa nunca escala privilegios.
- `rule_count` se informa aunque no se pase `--rules`; el arreglo `rules` solo
  se completa en JSON cuando se usa `--rules`.
