# Layout del código

[Índice de estructura](../estructura.md) · [English version](../../en/structure/02-code-layout.md)

## Layout del repositorio

```text
net/
├── Cargo.toml
├── Cargo.lock
├── xfetch-layer.json
├── index.json
├── xfetch-artifacts.json
├── README.md
├── CHANGELOG.md
├── CONTRIBUTING.md
├── CODE_OF_CONDUCT.md
├── SECURITY.md
├── LICENSE
├── .gitignore
├── .github/workflows/
│   ├── ci.yml
│   ├── security.yml
│   └── native-artifacts.yml
├── scripts/
│   ├── generate_catalog.py
│   ├── ci.sh
│   └── native-artifacts.sh
├── docs/
│   ├── README.md
│   ├── en/
│   │   ├── 01-overview.md
│   │   ├── 02-usage.md
│   │   ├── 03-feature-contracts.md
│   │   ├── 04-development.md
│   │   ├── 05-testing.md
│   │   ├── 06-release.md
│   │   ├── 07-troubleshooting.md
│   │   ├── structure.md
│   │   ├── features/
│   │   │   └── <feature>.md
│   │   └── structure/
│   │       ├── 01-architecture.md
│   │       ├── 02-code-layout.md
│   │       ├── 03-layer-and-release.md
│   │       ├── 04-development.md
│   │       └── 05-candidates-and-boundaries.md
│   └── es/
│       ├── 01-vision-general.md
│       ├── 02-uso.md
│       ├── 03-contratos-de-features.md
│       ├── 04-desarrollo.md
│       ├── 05-pruebas.md
│       ├── 06-publicacion.md
│       ├── 07-solucion-de-problemas.md
│       ├── estructura.md
│       ├── features/
│       │   └── <feature>.md
│       └── structure/
│           ├── 01-architecture.md
│           ├── 02-code-layout.md
│           ├── 03-layer-and-release.md
│           ├── 04-development.md
│           └── 05-candidates-and-boundaries.md
└── src/
    ├── main.rs
    └── features/
        ├── mod.rs
        ├── feature.rs
        ├── layer.rs
        ├── layer/
        │   └── tests.rs
        ├── registry.rs
        ├── help.rs
        ├── util/
        │   ├── mod.rs
        │   ├── args.rs
        │   ├── fs.rs
        │   ├── process.rs
        │   └── ...
        └── <feature>/
            ├── mod.rs
            ├── help.rs
            ├── tests.rs
            ├── <helper>.rs
            └── <subcommand>/
                ├── mod.rs
                ├── help.rs
                ├── tests.rs
                └── <support>.rs
```

La lista de features bajo `src/features/` y `docs/<lang>/features/` se crea a
medida que se implementan las features. Todavía no existe ningún slice de
feature; el conjunto inicial se elige de
[Candidatas y límites](05-candidates-and-boundaries.md).

### `src/main.rs`

El punto de entrada solo llama a `features::run()`. No contiene protocolo,
parseo de argumentos ni lógica de features.

### `src/features/`

`src/features/mod.rs` es la única exportación de la capa. El macro
`declare_features!` declara los módulos de features y construye el registro
desde una sola lista.

- `feature.rs` define el trait interno `Feature`: `name`, `summary`, `run` y
  `describe`.
- `layer.rs` lee `LayerRequest`, gestiona `command`, `describe`, `pre_fetch` y
  `post_render`, despacha las features, es dueño del help superior y escribe un
  `LayerResponse`.
- `registry.rs` resuelve una feature por nombre.

Cada feature es una carpeta con su árbol de módulos y `help.rs`; cuando un
módulo tiene tests, viven en un `tests.rs` hermano. El `mod.rs` de la feature
posee la implementación de `Feature`, el dispatch de comandos y la ayuda del
nivel feature; cada módulo de comando mantiene su propio parseo de argumentos,
salida de texto, `help.rs` del comando y `tests.rs` hermano opcional. La
documentación de features no se guarda bajo `src/`; vive en
`docs/en/features/<feature>.md` y `docs/es/features/<feature>.md` con la
morfología completa de cada comando.

La ayuda es gradual: `features/help.rs` renderiza la lista de features de nivel
superior, `<feature>/help.rs` renderiza los comandos de la feature y
`<command>/help.rs` renderiza solo la sinopsis y opciones de ese comando.
`layer.rs` y los `mod.rs` de feature despachan al módulo de ayuda
correspondiente.

Una feature con varios subcomandos relacionados debería agruparlos como `dev`
agrupa `review`: una carpeta por subcomando, helpers del grupo en la raíz del
grupo y un archivo de helpers de toda la feature solo cuando varias subfeatures
lo comparten. Los comandos con mucha salida separan colección, modelado y
renderizado para que los tests puedan ejercitar parsers y reglas sin tocar el
estado de red del host.

## El límite con `rscluster`

El crate de la capa no contiene conocimiento de red reutilizable que pertenezca
a una librería. La división es:

| Territorio | Posee |
| --- | --- |
| Repositorio `rscluster/<crate>` | Modelos puros, parsers de snapshots, helpers de direcciones/CIDR, reglas de revisión, parsers de configuración, constantes de protocolo, esquemas de reporte y renderers |
| `xfetch-layers/net` | Manejo del protocolo, parseo CLI, dispatch de features, ayuda gradual, orquestación de IO acotada, formateo específico de la capa e integración con xfetch |

Los crates de `rscluster` nunca dependen de `xfetch-layer-api`, de xfetch ni de
la capa `net`. La capa depende de ellos por versión desde crates.io. El trabajo
local multi-repo usa un parche de ruta en `.cargo/config.toml` ignorado por
git. Cada crate de `rscluster` es un repositorio completo con su propio
`Cargo.toml`, tests, README, licencia, changelog y CI.

## Features actuales

| Módulo | Comando | Propósito | Referencia |
| --- | --- | --- | --- |
| `summary/` | `xfetch net summary` | Snapshot consolidado de red local | [summary](../features/summary.md) |
| `interfaces/` | `xfetch net interfaces` | Interfaces, direcciones y estado de enlace | [interfaces](../features/interfaces.md) |
| `routes/` | `xfetch net routes` | Tablas de ruteo IPv4/IPv6 y defaults | [routes](../features/routes.md) |
| `neighbors/` | `xfetch net neighbors` | Caché de vecinos ARP y NDP | [neighbors](../features/neighbors.md) |
| `ports/` | `xfetch net ports` | Sockets en escucha y conexiones | [ports](../features/ports.md) |
| `dns/` | `xfetch net dns` | Resolvers, hosts y consulta DNS | [dns](../features/dns.md) |
| `traffic/` | `xfetch net traffic` | Contadores y tasas por interfaz | [traffic](../features/traffic.md) |
| `firewall/` | `xfetch net firewall` | Estado local read-only del firewall | [firewall](../features/firewall.md) |
| `wireless/` | `xfetch net wireless` | Estado local del enlace wireless | [wireless](../features/wireless.md) |
| `review/` | `xfetch net review` | Revisión local por reglas | [review](../features/review.md) |
| `probe/` | `xfetch net probe` | Sondeo explícito y acotado | [probe](../features/probe.md) |
| `report/` | `xfetch net report` | Reporte de snapshot local versionado | [report](../features/report.md) |

Los grupos con subcomandos son `dns` (`resolvers`, `hosts`, `query`) y `review`
(`listeners`, `config`, `hygiene`, `all`); cada subcomando tiene su carpeta con
`mod.rs` y `help.rs`.
