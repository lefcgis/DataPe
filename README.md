# DataPe

**Español** · [Português](README.pt.md) · [Runasimi (quechua)](README.qu.md)

Plugin de [RustGIS](https://github.com/opengeos/RustGIS) que trae **datos geoespaciales públicos del Perú**
a tu zona de estudio, desde los servicios que las entidades registran en la
[GeoIDEP](https://www.geoidep.gob.pe/catalogo-nacional-de-servicios-web).

## Qué hace

1. **Zona de estudio**: un departamento (límite oficial del INEI), un recuadro que dibujas en el mapa,
   o los polígonos que tengas seleccionados (por ejemplo, un distrito).
2. **Temas**: 19 capas WFS que llegan **solo para tu zona** y recortadas por su contorno:

   | Grupo | Temas (entidad) |
   |---|---|
   | Límites y poblados | Departamentos, provincias, distritos y centros poblados (INEI); capitales provinciales (IGN) |
   | Naturaleza y territorio | Áreas naturales protegidas y zonas de amortiguamiento (SERNANP); humedales Ramsar, ecosistemas y comunidades nativas (MINAM); ecosistemas frágiles (SERFOR) |
   | Conectividad | Red vial nacional, departamental y vecinal (MTC) |
   | Riesgos | Sismos históricos e instrumentales (IGP); peligros geológicos (INGEMMET) |
   | Recursos | Concesiones mineras (MINAM) y forestales (SERFOR) |

3. **Servidores GeoIDEP**: guarda en *Data Sources* los servidores WMS de una entidad
   (313 servidores verificados de 28 entidades: SENAMHI, OEFA, IGN, IGP, MINAM, INEI…).

## Usarlo

En RustGIS 0.10 o posterior: **Plugins › Plugin Manager › Settings › Add Plugin Folder…** y elige la carpeta `pkg/`
(o instala el `.rgplugin` de `dist/`). Aparece la pestaña **DataPe** en la cinta y el panel **DataPe**.

## Desarrollo

```sh
rustup target add wasm32-unknown-unknown
./scripts/empaquetar.sh                 # pruebas + compilación + dist/datape-<versión>.rgplugin
python3 scripts/actualizar_servidores.py  # vuelve a leer y probar el catálogo WMS de GeoIDEP
python3 scripts/generar_manifiesto.py     # plugin.json desde datos/temas.csv
```

- `datos/temas.csv`: los temas (servicio WFS, capa, color). Tras cambiarlo, corre `generar_manifiesto.py`.
- `datos/servidores.csv`: generado; no editar a mano.

## Idiomas

- **Español**: el idioma en que está escrito el plugin.
- **Portugués**: el plugin completo (cinta, panel, ayudas y mensajes). Se activa solo cuando RustGIS está en
  portugués (*Settings › Language*). Las traducciones están en `datos/i18n/pt.json` (texto en español → texto
  traducido); `generar_manifiesto.py` las copia a `plugin.json`.
- **Quechua**: solo esta página ([README.qu.md](README.qu.md)). RustGIS no trae el quechua entre los idiomas de su
  interfaz, así que el plugin no puede mostrarse en quechua.
  **Falta que la revise un hablante nativo**: la hoja [docs/revision-quechua.md](docs/revision-quechua.md)
  pone cada frase junto a su sentido en castellano, para revisarla sin saber de mapas ni de programación.

Para sumar otro idioma de RustGIS, copia `datos/i18n/pt.json` con el código del idioma (por ejemplo `fr.json`),
traduce los valores y corre `./scripts/empaquetar.sh`. Los nombres de las capas en el mapa quedan en español.

## Créditos y licencias

- Código: MIT © 2026 Luis Ferrer.
- Los datos son de las entidades que los publican (cada capa lleva su sigla en el nombre); sus condiciones
  de uso son las de cada entidad.
- La idea de trabajar por zona de estudio (traer solo lo que cruza el área y recortarlo) se inspira en
  [BrasilData](https://github.com/elpidioassinaturas/BrasilData), de Elpídio Filho (MIT).
