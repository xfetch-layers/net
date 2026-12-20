# Capa y release

[Índice de estructura](../estructura.md) · [English version](../../en/structure/03-layer-and-release.md)

## Manifiesto de la capa

`xfetch-layer.json` en la raíz del repositorio (valores previstos; usá la
versión que coincida con `Cargo.toml` e `index.json` cuando se cree el crate):

```json
{
  "manifest_version": 1,
  "name": "net",
  "version": "0.1.0",
  "description": "Local network monitoring toolkit for xfetch",
  "kind": "layer",
  "runtime": "native",
  "entry": "run",
  "sdk_version": "0.3.3",
  "min_xfetch_version": "1.0.5",
  "limits": {
    "timeout_ms": 30000,
    "memory_mb": 64,
    "output_kb": 128,
    "host_call_kb": 64
  }
}
```

El directorio, el nombre del manifiesto, el nombre de instalación y el binario
usan `net`:

```text
xfetch-layer-net
```

## Entrada de catálogo

`index.json` contiene exactamente una entrada:

```json
{
  "schema_version": 1,
  "catalog_version": "0.1.0",
  "entries": [
    {
      "name": "net",
      "description": "Local network monitoring toolkit for xfetch",
      "version": "0.1.0",
      "kind": "layer",
      "runtime": "native",
      "path": ".",
      "install": "net",
      "sdk_version": "0.3.3",
      "min_xfetch_version": "1.0.5"
    }
  ]
}
```

`path` es `.` porque la raíz del repositorio es el source de la capa. Generalo
con `scripts/generate_catalog.py`; no lo edites a mano:

```bash
python3 scripts/generate_catalog.py
python3 scripts/generate_catalog.py --check
```

El sidecar `xfetch-artifacts.json` en la raíz lista la URL y el SHA-256 del
binario nativo precompilado por cada target triple. Lo actualiza el workflow de
artefactos nativos en `main`; no se edita a mano. Durante beta el workflow
`.github/workflows/native-artifacts.yml` está completamente comentado para que
un push a `main` no compile ni publique artefactos precompilados; las
instalaciones compilan desde fuente hasta reactivar el workflow.

## Release

1. Sube `version` en `Cargo.toml` y `xfetch-layer.json`.
2. Actualiza `CHANGELOG.md`.
3. Regenera `index.json`.
4. Ejecuta `bash scripts/ci.sh`.
5. Pusheá o mergeá a `main`; el workflow `Native artifacts` prueba, etiqueta
   `vX.Y.Z`, compila los targets soportados, publica los assets del release y
   actualiza `xfetch-artifacts.json`.
6. Verifica la limpieza Git y el tag de release con
   `xfetch git release <version>`.
7. Asegura que la ruta `net` esté registrada en
   `xfetch-layers/catalog/index.json` con la siguiente prioridad, y validala
   con `python3 scripts/validate.py`. Hasta que exista la ruta, el uso local es
   `xfetch layer install ./xfetch-layers/net` o `--repo`.

## Dependencias de `rscluster`

La lógica de red reutilizable vive en repositorios externos bajo la
organización [`rscluster`](https://github.com/rscluster). Cada crate se publica
de forma independiente en crates.io, con su propia versión, tests, README,
licencia, changelog y CI. Producción y las releases lo declaran como
dependencia solo por versión (`netsrs = "0.1.0"`) y no lo venden ni lo
publican.

Durante el desarrollo local multi-repo, un parche de ruta en
`.cargo/config.toml` ignorado por git puede apuntar temporalmente a un checkout
del workspace; la ruta depende del layout (por ejemplo `../ruta/a/netsrs`).
Nunca commitees rutas locales: producción, CI y las releases del catálogo deben
resolver el crate desde crates.io. Ver [Desarrollo](04-development.md).
