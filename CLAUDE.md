# DataPe — plugin de RustGIS con datos de la GeoIDEP (Perú)

Repo destino: https://github.com/lefcgis/DataPe (aún no creado). Autor: Luis Ferrer (lefcgis).
Explicaciones al usuario "nivel pollito" y en español.

## Decisiones (por qué es así)
- Misma arquitectura que BrasilData (MIT, Elpídio Filho), reescrita desde cero: zona de estudio como
  capa de nombre fijo (`DataPe · Zona de estudio`), temas por `service.add` con `bbox` + `gp.run clip`,
  servidores WMS por `sources.save`. El crédito a BrasilData va en README, textos.rs (Acerca) — no quitarlo.
- Lo visual que un plugin puede cambiar: nombres, textos, íconos, estructura del panel/cinta y colores
  de las capas. **La fuente, el color de la interfaz y la forma de los botones los dibuja RustGIS**:
  un plugin no los controla.
- Diferencias con BrasilData: panel con pestañas (`tabs`), zona por recuadro dibujado (`pick` box),
  zona por departamento (WFS INEI con `CQL_FILTER=ccdd='NN'`), rojo bandera `#D91023` para la zona,
  paleta propia por tema, bienvenida en la primera apertura (ajuste `bienvenida-vista`).
- `service.add`/`layer.addUrl` en el escritorio responden `{"pending": true}` y RustGIS **vuelve a
  correr el comando**: todo lo previo a esa llamada debe poder repetirse; reemplazar capas después.
- No usar la clave `output` en `gp.run`: RustGIS la toma como archivo y exige permiso `files`.
- `minRustgisVersion` 0.10.0 (tabs, pick, choice). El fork local de RustGIS se actualizó a 0.10.

## Datos
- `datos/temas.csv` (a mano, 19 temas WFS probados el 2026-12-08). Descartados: ferrocarril MTC (vacío),
  geología/suelos IGP (solo Ica), WFS del ANA (error 500 en todos).
- `datos/servidores.csv` lo genera `scripts/actualizar_servidores.py` (313 WMS vivos de 28 entidades).
- `plugin.json` lo genera `scripts/generar_manifiesto.py` — no editarlo a mano.

## Comandos útiles
- `./scripts/empaquetar.sh` → pruebas + wasm + `dist/datape-<v>.rgplugin` y carpeta `pkg/`.
- Probar en RustGIS: Plugins › Plugin Manager › Settings › Add Plugin Folder… → `pkg/`.

## Bitácora
- **2026-12-08** — v0.1.0 creada: 27 comandos, 8 pruebas OK, wasm 277 KB, clippy limpio.
  Instalada copiando `dist/datape-0.1.0.rgplugin` a `~/.local/share/rustgis/plugins/` (RustGIS carga
  al arrancar todo `.rgplugin` de esa carpeta). Probada a mano en la app: zona por departamento y
  temas funcionan.
