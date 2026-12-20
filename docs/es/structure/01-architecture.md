# Arquitectura

[Índice de estructura](../estructura.md) · [English version](../../en/structure/01-architecture.md)

## Un repositorio, una capa, varias features

`xfetch-layers/net` es **una sola capa**. Se instala una vez:

```bash
xfetch layer install net
```

y expone un conjunto de features de monitorización de red local:

```bash
xfetch net summary
xfetch net interfaces
xfetch net routes
xfetch net neighbors
xfetch net ports
xfetch net dns
xfetch net traffic
xfetch net firewall
xfetch net wireless
xfetch net review
```

Las features son módulos de un mismo crate. No son capas independientes y no
tienen entradas de catálogo independientes. Añadir una feature es actualizar la
misma capa `net`. El conjunto de ejemplo de arriba es la superficie candidata
descrita en [Candidatas y límites](05-candidates-and-boundaries.md); los slices
iniciales se eligen antes de empezar la implementación.

La lógica de red reutilizable vive en crates externos publicados desde la
organización `rscluster` ([rscluster](https://github.com/rscluster)): modelos y
parsers de snapshots, helpers de direcciones/CIDR, reglas de revisión, parsers
de configuración, esquemas de reporte y renderers. Cada crate es un repositorio
completo propio con sus tests, README, licencia, CI y ciclo de release,
consumido como dependencia versionada desde crates.io. Es el mismo modelo que
la capa `dev` usa con [`reviewers`](https://github.com/rscluster/reviewers) y
[`dirrs`](https://github.com/rscluster/dirrs). El estado de git vive en la capa
`git` separada; el inventario de seguridad, la firma y el manejo de claves viven
en la capa `security` separada.

## Por qué este modelo

- Una instalación, una actualización, una versión.
- Parseo de argumentos, salida JSON, ayuda y tests compartidos.
- Sin ruido de catálogo: una entrada, `net`.
- Los límites de cada feature quedan dentro de `src/features/`; la lógica
  reutilizable vive en crates de `rscluster` con versionado independiente.
- La capa puede crecer sin multiplicar repositorios ni pasos de instalación.
- El conocimiento de red queda reutilizable fuera de xfetch.

## Arquitectura y patrón de diseño

La capa es un **monolito modular** pragmático organizado **feature-first**
(package-by-feature, no package-by-layer). Cada directorio de primer nivel bajo
`src/features/` es una rebanada vertical que es dueña de los comandos, el
parseo, la orquestación de IO y la salida de un dominio de red. Añadir una
feature añade una rebanada; no añade un crate, un repositorio ni una entrada de
catálogo.

Dentro de una rebanada el código sigue cuatro ideas:

1. **Fachada de módulo.** Una carpeta de feature expone una superficie chica y
   estable desde su `mod.rs`. El `mod.rs` de la feature posee la implementación
   de `Feature`, el dispatch de comandos y la ayuda del nivel feature. Las
   fachadas de grupo solo declaran submódulos y reexportan con `pub(crate) use`
   lo que otro código puede usar; los módulos de feature reexportan solo sus
   puntos de entrada curados. Las rutas de los comandos se mantienen estables
   aunque la implementación se divida, así los refactors quedan locales.
2. **Una responsabilidad por módulo.** Cada subcomando vive en su propia carpeta
   con el nombre del comando, con módulos de apoyo cortos dentro cuando hace
   falta (`collect.rs`, `parse.rs`, `render.rs`, `options.rs`). El parseo,
   modelos y reglas reutilizables se delegan a crates de `rscluster`. Los
   helpers compartidos por comandos hermanos quedan al lado de esas carpetas;
   los helpers compartidos por toda la feature viven en la raíz de la feature
   en lugar de un `utils` cajón de sastre. El parseo compartido de flags CLI
   vive en `util/args.rs`.
3. **Command pattern.** Cada feature implementa el trait `Feature` (`name`,
   `summary`, `run`, `describe`) y expone un `static FEATURE`. La función
   `execute` de la feature parsea el primer argumento y despacha al subcomando
   correspondiente; `describe` devuelve la metadata `LayerCommand` que usan el
   `--help` y el registro de la capa, y reutiliza `summary()` como descripción.
   La ayuda es gradual: `xfetch net --help` lista features, la ayuda de una
   feature lista sus comandos y la de un comando muestra solo su uso y sus
   opciones.
4. **Collect → model → render.** La colección de datos (lecturas acotadas de
   procfs, sysfs, `/etc`, netlink o subprocesos acotados) está separada del
   parseo y de la presentación. Los comandos colectan en un snapshot chico,
   arman un modelo/DTO a través del crate de `rscluster` y luego lo renderizan
   como texto o JSON. Los parsers y validadores están aislados de la IO.

Convenciones:

- Los tests viven junto al módulo que prueban en un `tests.rs` hermano
  declarado con `#[cfg(test)] mod tests;`. No se usan módulos de tests inline.
- El texto de ayuda se separa por nivel en archivos `help.rs`:
  `features/help.rs` para la capa, `<feature>/help.rs` para una feature y
  `<command>/help.rs` para un comando. Los módulos de comando poseen el
  parseo/dispatch y llaman a su `help.rs`.
- **El código queda libre de Markdown.** La documentación de features vive en
  `docs/en/features/<feature>.md` y `docs/es/features/<feature>.md`; no hay
  archivos `.md` bajo `src/`.
- **Un subcomando = una carpeta con su nombre.** La carpeta del comando contiene
  `mod.rs` y sus módulos de apoyo; la fachada del módulo queda en el nivel de la
  feature o del grupo.
- Los límites y constantes viven en el módulo que los posee.
- `main.rs`, `layer.rs`, `registry.rs` y `feature.rs` quedan finos; el código de
  una feature no los edita para un comando normal.
- `util/` también está dividido por concern (`args`, `fs`, `process`, `format`,
  ...) y se reexporta mediante una fachada, así los call sites siguen usando
  `util::is_help`, `util::parse_json_args` y rutas similares.
- Los comandos de red son read-only y locales por defecto; cualquier sondeo
  activo es un opt-in explícito, documentado y acotado. Los secretos e
  identificadores sensibles de red no se imprimen por defecto.

No es ports-and-adapters ni clean architecture: no hay capas
domain/application/infrastructure dentro del crate de la capa. Es un **monolito
modular feature-first con fachadas de módulo y dispatch explícito de comandos**,
con la lógica reutilizable en crates externos de `rscluster` y código y
documentación de features en árboles separados.
