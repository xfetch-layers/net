# Desarrollo

[Índice de estructura](../estructura.md) · [English version](../../en/structure/04-development.md)

## Añadir una feature

1. Crear `src/features/<name>/mod.rs` con su implementación de `Feature` y su
   `static FEATURE` más un `help.rs` de feature y, cuando tiene tests, un
   `tests.rs` hermano. Si la feature tiene subcomandos, crear una carpeta por
   subcomando con su nombre (`<subcomando>/mod.rs`) con su propio `help.rs` y
   `tests.rs` opcional.
2. Añadir `<name>` a `declare_features!` en `src/features/mod.rs`.
3. Añadir su referencia de feature en `docs/en/features/<name>.md` y
   `docs/es/features/<name>.md` con la morfología completa de comandos, y
   enlazarla desde `README.md`, `docs/README.md` y las guías de estructura.
4. Añadir tests.
5. Ejecutar `bash scripts/ci.sh`.

No edites `src/main.rs`, `src/features/layer.rs` ni
`src/features/registry.rs` para una feature de comando normal. No añadas una
entrada de catálogo nueva ni separes la feature a otro repositorio salvo que
deje de ser una feature de monitorización de red local.

## Contrato de features

Cada feature debería:

- aceptar `-h`/`--help` en feature y comando con ayuda gradual (lista de
  features → comandos de la feature → opciones del comando) renderizada desde
  el `help.rs` de cada nivel;
- soportar `--json` cuando produce datos estructurados;
- imprimir texto legible por defecto;
- usar stdout para el resultado y stderr para diagnóstico;
- devolver exit code distinto de cero para entrada inválida cuando sea un
  validador; las features de revisión salen con código `2` cuando reportan
  hallazgos o entrada inválida;
- acotar lecturas de archivos, cantidad de líneas, tamaño de snapshots y salida
  de subprocesos;
- quedarse local y read-only por defecto; un comando que toque la red de forma
  activa (consulta DNS, probe, chequeos tipo ping) debe ser explícito,
  documentado, acotado por timeout y nunca ejecutarse por defecto ni desde un
  hook;
- no requerir root por defecto; cuando una fuente no es legible, degradar con
  gracia e informar la limitación en lugar de fallar en silencio o escalar;
- no imprimir secretos ni valores sensibles por defecto (passphrases Wi-Fi,
  claves, tokens, leases DHCP, payloads de paquetes, rutas privadas); redactar
  campos sensibles como SSIDs salvo que exista un flag opt-in documentado;
- mantener el parseo específico de plataforma (`cfg(target_os = ...)`) en los
  bordes de plataforma, con modelos portables y tests basados en fixtures
  capturados.

## Validación

```bash
bash scripts/ci.sh
```

Ejecuta:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json
python3 -m json.tool xfetch-artifacts.json
```

## Instalación local

```bash
cargo build
xfetch layer install .
xfetch net summary
```

La ruta directa usa el working tree. Un install por nombre desde catálogo usa
el catálogo central de enrutamiento y solo ve contenido commiteado.

## Modelo de dependencias

Producción y las releases resuelven dependencias desde crates.io:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
netsrs = "0.1.0"
serde_json = "1"
```

La lógica de red reutilizable viene del crate externo `rscluster/netsrs`.
Durante el desarrollo local multi-repo, un `.cargo/config.toml` opcional
ignorado por git puede apuntar temporalmente Cargo a checkouts del workspace;
las rutas de abajo son ejemplos y dependen del layout de tu workspace:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../ruta/a/xfetch-cli/api/crates/layer-api" }
netsrs = { path = "../ruta/a/netsrs" }
```

Mantené ese archivo solo en local e ignorado por git; no commitees overrides ni
parches de rutas locales. Producción, CI y las releases del catálogo deben usar
las versiones de crates.io de arriba.

## Trabajar con crates de `rscluster`

1. Crear el crate como repositorio completo bajo `rscluster/<crate>` con
   `Cargo.toml`, `src/`, tests, `README.md`, `LICENSE`, `CHANGELOG.md` y CI.
2. Mantenerlo independiente de xfetch, de la capa y del CLI de net; expone
   modelos, parsers, reglas o renderers con sus propios tests y fixtures.
3. Publicarlo de forma independiente en crates.io con su propia versión.
4. Subir la versión de la dependencia solo por versión en el `Cargo.toml` de la
   capa.
5. Usar un parche local en `.cargo/config.toml` solo mientras se iteran cambios
   sin publicar.
