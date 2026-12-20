# Candidatas y límites

[Índice de estructura](../estructura.md) · [English version](../../en/structure/05-candidates-and-boundaries.md)

## Features candidatas de monitorización de red local

Adiciones read-only y locales por defecto que encajan en la capa `net` y **no**
se solapan con las capas `dev`, `git` ni `security`. Mantienen el contrato de
feature (`--help`, `--json` cuando hay datos estructurados, IO acotada, local
por defecto, sin exponer secretos) y salen con código `2` ante entrada inválida
o hallazgos de revisión. Los sondeos activos son comandos separados, explícitos
y opt-in.

| Candidata | Comando | Por qué encaja |
| --- | --- | --- |
| Resumen | `xfetch net summary [--json]` | Consolida interfaces, direcciones, rutas, DNS, vecinos y sockets en escucha en un snapshot; el hook `post_render` opcional agrega una línea compacta. |
| Interfaces | `xfetch net interfaces [--json] [--all]` | Enumera enlaces: nombre, tipo (loopback, ethernet, wireless, bridge, tun, veth, docker), operstate, MTU, MAC, CIDRs IPv4/IPv6 y flags. |
| Rutas | `xfetch net routes [--json] [--family ipv4\|ipv6]` | Muestra tablas de ruteo, gateways por defecto, métricas y dispositivos; detecta defaults múltiples o ausentes. |
| Vecinos | `xfetch net neighbors [--json] [--family ipv4\|ipv6]` | Lee cachés ARP/NDP: IP, MAC, estado, interfaz; marca entradas duplicadas o en conflicto. |
| Puertos / sockets | `xfetch net ports [--listening] [--tcp\|--udp] [--process] [--json]` | Lista sockets locales en escucha y conexiones establecidas con dirección, estado, pid/proceso cuando está permitido. |
| DNS | `xfetch net dns resolvers\|hosts [--json]` y `xfetch net dns query <name> [--type ...]` | Parsea configuración de resolvers y overrides de hosts offline; `query` hace una consulta DNS explícita y acotada. |
| Tráfico | `xfetch net traffic [--json] [--sample-ms N]` | Contadores por interfaz (bytes, paquetes, errores, drops rx/tx) desde procfs/sysfs; tasa opcional con dos muestras. |
| Firewall | `xfetch net firewall [--json] [--rules]` | Estado local read-only del firewall (nftables, iptables, ufw, firewalld), políticas por defecto, conteo de reglas y reglas cuando son legibles. |
| Wireless | `xfetch net wireless [--json]` | Estado del enlace Wi-Fi local (interfaz, señal, calidad, bitrate, canal) con SSID redactado por defecto. |
| Revisión | `xfetch net review [listeners\|config\|hygiene\|all] [--json]` | Revisión local por reglas sobre snapshots: binds públicos, múltiples defaults, vecinos duplicados, enlaces en modo promiscuo, DNS ausente, conjunto de listeners sospechoso. |
| Probe (activo) | `xfetch net probe <host> [--tcp PORT] [--timeout-ms N] [--json]` | Chequeo de conectividad explícito y acotado; nunca por defecto ni desde hooks. |
| Reporte / snapshot | `xfetch net report [--json]` | Esquema versionado de snapshot local para guardar y comparar estado de red en el tiempo. |

El hook `post_render` opcional puede agregar una línea compacta de red (por
ejemplo cantidad de interfaces, ruta por defecto y cantidad de sockets en
escucha), igual que `dev` agrega conteos de líneas. Debe seguir siendo
read-only y acotado.

## Librerías candidatas de `rscluster`

La lógica reutilizable se publica como repositorios completos bajo `rscluster` y
se consume por versión, nunca copiada dentro de la capa:

| Responsabilidad | Por qué un crate separado |
| --- | --- |
| Modelo de snapshot y parsers | Structs portables y parsers de `/proc/net/*`, `/sys/class/net`, volcados netlink y fixtures capturados. |
| Helpers de interfaces, direcciones y CIDR | Clasificación de direcciones, manejo de familias, matemática de prefijos y detección de tipo de interfaz. |
| Modelos de rutas y vecinos | Entradas de ruta/ARP/NDP, detección de conflictos y análisis de rutas por defecto. |
| Parseo de tablas de sockets | Parseo de tabla de sockets TCP/UDP/UNIX y mapeo de inodos a procesos sin dependencias de xfetch. |
| Parseo de resolvers y hosts | Parseo de `/etc/resolv.conf`, `/etc/hosts` y reglas de dominios de búsqueda; validación pura. |
| Contadores y tasas de tráfico | Deltas de contadores, manejo de wrap y matemática de tasas para estadísticas de interfaz. |
| Reglas de revisión | Motor de reglas puro sobre snapshots que produce diagnósticos estructurados y semántica de exit. |
| Esquema y renderizado de reportes | Esquema versionado de snapshot, modelo JSON y renderers de texto compartidos por las features. |

Creá un crate solo cuando tenga una superficie reutilizable cohesiva, y dale
sus propios tests, README, licencia, changelog, CI y ciclo de release.

## Límite con otras capas y alcance

- **`dev`**: flujo de desarrollo, proyecto, herramientas y revisión de
  documentos. `net` no revisa documentos ni manifiestos de proyecto.
- **`git`**: estado de Git y chequeos de repositorio. `net` no lee estado de
  Git.
- **`security`**: inventario de seguridad, firma/verificación OpenSSH, hashing,
  generación de manifiestos, escaneo de secretos y manejo de claves SSH. `net`
  no debe hashear ni firmar artefactos, exponer secretos ni recolectar metadata
  de seguridad.
- **Excluido deliberadamente de `net` por defecto**: escaneo de internet o
  descubrimiento masivo de hosts, captura de paquetes o intercepción de tráfico,
  extracción de credenciales o payloads, cambio de direcciones/rutas/reglas de
  firewall, MITM o ARP spoofing, y cualquier operación que requiera root o raw
  sockets sin un diseño separado explícito.
- **Regla local-first**: las lecturas pasivas de estado del kernel/interfaces
  son el default. Los sondeos activos son comandos opt-in explícitos con
  timeouts, salida acotada y documentación clara. Los hooks quedan read-only o
  pasivos.
