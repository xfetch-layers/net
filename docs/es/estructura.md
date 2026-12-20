# Estructura

> X: **Monolito modular feature-first: un crate de capa instalable con features como slices verticales que poseen comandos, parseo, IO y tests, respaldado por crates externos de `rscluster` para la lógica de red reutilizable; fachadas de módulo, dispatch explícito de comandos, un núcleo de protocolo delgado y la documentación de cada feature separada del código en `docs/<lang>/features/`.**

## Dónde vive cada cosa

Cuatro territorios de primer nivel separan código, documentación, automatización
y metadatos de la capa. Las flechas explican qué pertenece a cada nivel y qué
puede vivir dentro.

```text
net/                                  -> raíz del repositorio: una capa instalable
├── Cargo.toml, Cargo.lock, xfetch-layer.json, index.json, README.md, CHANGELOG.md
│                                     -> crate, manifiesto de capa, entrada de catálogo, entrada e historial
├── src/                              -> SOLO CÓDIGO: aquí no viven archivos Markdown
│   ├── main.rs                       -> punto de entrada del binario; llama a features::run()
│   └── features/                     -> una carpeta por feature (slice vertical)
│       ├── mod.rs, feature.rs, layer.rs, registry.rs -> núcleo de protocolo y registro, delgado
│       ├── help.rs                   -> --help gradual de nivel superior
│       ├── util/                     -> helpers compartidos por concern (args, fs, process, format, ...)
│       └── <feature>/                -> mod.rs (impl de Feature + dispatch) + help.rs (+ tests.rs si hay tests)
│           └── <subcomando>/         -> mod.rs + help.rs (+ tests.rs si hay tests) + archivos de apoyo (detect, render, options, ...)
│           ├── <grupo>/              -> fachada de grupo opcional + helpers + carpetas de subcomandos
│           └── <helper>.rs           -> helpers de toda la feature
├── docs/                             -> SOLO DOCUMENTACIÓN: espeja idiomas
│   ├── README.md                     -> índice de documentación
│   ├── en/                           -> guías 01–07, structure.md mapa/índice, features/<feature>.md, structure/*.md
│   └── es/                           -> guías 01–07, estructura.md mapa/índice, features/<feature>.md, structure/*.md
├── scripts/                          -> generate_catalog.py, ci.sh y native-artifacts.sh
└── .github/workflows/                -> ci.yml, security.yml y native-artifacts.yml
```

## Dónde vive la lógica: `rscluster`

La lógica reutilizable de la capa `net` vive en la organización **`rscluster`**:
cada crate es un repositorio completo propio (`rscluster/<crate>`) con su
crate, tests, README, licencia, changelog, CI y ciclo de release. La capa
consume esos crates como dependencias versionadas publicadas en crates.io; no
vende ni copia su código.

La división replica el modelo de la capa `dev` con `reviewers` y `dirrs`:

- **Los repositorios `rscluster/<crate>`** contienen la lógica de red
  reutilizable: modelos de datos, parsers de snapshots de red del sistema,
  helpers de direcciones y CIDR, reglas de revisión, parsers de configuración y
  protocolos, esquemas de reporte y renderers que no dependen de xfetch ni del
  crate de la capa.
- **`xfetch-layers/net`** posee el protocolo de capa, la superficie CLI, el
  dispatch de features, la ayuda gradual, la presentación JSON/texto, la
  orquestación de IO acotada y el pegamento específico de la capa.
- **La dirección de dependencia es única:** la capa depende de los crates de
  `rscluster`, nunca al revés. Los crates de `rscluster` no conocen las capas,
  xfetch ni el CLI de net.

Durante el desarrollo local multi-repo, un `.cargo/config.toml` ignorado por
git puede parchear temporalmente un crate a un checkout local del workspace; la
ruta relativa depende del layout de tu workspace (por ejemplo
`../ruta/a/<crate>`). Producción y las releases deben usar las versiones de
crates.io declaradas en `Cargo.toml`, y la CI nunca aplica parches locales. Ver
[Desarrollo](structure/04-development.md).

## Reglas de lugar y subdivisión

- **Los dominios no se mezclan.** El código vive en `src/`, la documentación en
  `docs/`, la automatización en `scripts/` y `.github/`, los metadatos en la
  raíz. Ningún `.md` pertenece a `src/`.
- **La lógica reutilizable vive en un crate externo.** Los modelos, parsers,
  clasificadores, reglas de revisión y helpers de protocolo puros se publican
  como repositorios completos `rscluster/<crate>` y se declaran como
  dependencias solo por versión. La capa mantiene el parseo CLI, la
  orquestación de IO y la presentación.
- **Una feature = una carpeta de código + un archivo de documentación por
  idioma.** `<feature>` vive en `src/features/<feature>/` y se documenta en
  `docs/en/features/<feature>.md` y `docs/es/features/<feature>.md`. `mod.rs` es
  su fachada; cada subcomando tiene carpeta con `mod.rs` y módulos de apoyo
  cortos; los helpers de la feature quedan en su raíz; los compartidos por varias
  features viven en `util/`. Los tests van junto a su módulo.
- **La documentación espeja por idioma y audiencia.** `docs/en/` y `docs/es/`
  contienen guías generales, `structure.md`/`estructura.md` como mapa esencial e
  índice, `features/` con un archivo de morfología completa por feature y
  `structure/` con los capítulos detallados enlazados abajo. `docs/README.md`
  indexa ambos idiomas.
- **Núcleo delgado, crecimiento explícito.** `main.rs`, `layer.rs`,
  `registry.rs` y `feature.rs` quedan finos. Añadir una feature suma un slice,
  dos archivos de documentación, enlaces y tests; añadir un subcomando suma una
  carpeta y su sección en ambos archivos de la feature.

## Resumen del resto

Esta página es el mapa esencial; el material restante está dividido en docs
enfocados:

- **Modelo y arquitectura:** una capa instalable con features como módulos de un
  crate, usando crates externos de `rscluster` para la lógica de red
  reutilizable; monolito modular feature-first con fachadas, dispatch de
  comandos y collect → model → render.
- **Código y empaquetado:** árbol del repositorio, convenciones de división por
  feature, manifiesto de capa, entrada de catálogo y checklist de release.
- **Desarrollo y alcance:** añadir features/comandos, contratos, validación,
  instalación local, modelo de dependencia `xfetch-layer-api`, flujo de crates
  `rscluster`, features candidatas y límites con las capas `dev`, `git` y
  `security`.

## Índice de detalle de estructura

- [01 Arquitectura](structure/01-architecture.md) — modelo, por qué existe, patrón de diseño y convenciones.
- [02 Layout del código](structure/02-code-layout.md) — árbol del repositorio, núcleo delgado, convenciones de división y límite con rscluster.
- [03 Capa y release](structure/03-layer-and-release.md) — manifiesto, entrada de catálogo, checklist de release y dependencias rscluster.
- [04 Desarrollo](structure/04-development.md) — añadir features, contratos, validación, instalación local y dependencias.
- [05 Candidatas y límites](structure/05-candidates-and-boundaries.md) — features de red candidatas, librerías rscluster candidatas y límites entre capas.
