"""Genera plugin.json desde datos/temas.csv (los comandos de los temas y los menús de la cinta).

Uso (desde la carpeta del plugin):  python3 scripts/generar_manifiesto.py

Correrlo cada vez que cambie datos/temas.csv, una traducción de datos/i18n/ o la versión en Cargo.toml.

Las traducciones: datos/i18n/<idioma>.json (texto en español → texto traducido) pasan a la tabla
`i18n` del manifiesto. RustGIS traduce con ella lo que el manifiesto dice (botones, ayudas, panel)
y el plugin, los mensajes que arma al correr (src/idioma.rs). Los idiomas de la interfaz de RustGIS
son: de, es, fr, it, nl, pt, ru, tr, az, id, vi, fa, zh, zh-tw, ja, ko, ka (docs/plugins.md).
"""

from __future__ import annotations

import csv
import json
import re
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
VERSION = re.search(r'^version = "([^"]+)"', (RAIZ / "Cargo.toml").read_text(), re.M).group(1)

GRUPOS = [
    ("limites", "Límites", "graticule"),
    ("naturaleza", "Naturaleza", "drawing"),
    ("conectividad", "Conectividad", "directions"),
    ("riesgos", "Riesgos", "observation"),
    ("recursos", "Recursos", "cube"),
]

# Ícono de cada tema según su geometría.
ICONO = {
    "departamentos": "polygon_layer", "provincias": "polygon_layer", "distritos": "polygon_layer",
    "centros-poblados": "point_layer", "capitales-provinciales": "point_layer",
    "anp": "polygon_layer", "amortiguamiento": "buffer", "humedales-ramsar": "polygon_layer",
    "ecosistemas": "classify", "ecosistemas-fragiles": "polygon_layer", "comunidades-nativas": "polygon_layer",
    "vias-nacionales": "line_layer", "vias-departamentales": "line_layer", "vias-vecinales": "line_layer",
    "sismos-historicos": "point_layer", "sismos-instrumentales": "point_layer", "peligros-geologicos": "point_layer",
    "concesiones-mineras": "measure_area", "concesiones-forestales": "measure_area",
}


def textos_del_manifiesto(m: dict) -> list[str]:
    """Lo que RustGIS traduce del manifiesto: nombre, descripción, etiquetas y ayudas."""
    v = [m["name"], m["description"], m["panel"]["title"], m["panel"]["help"], m["tab"]["label"]]
    for c in m["commands"]:
        v += [c["label"], c["help"]]
    for i in m["panel"]["items"]:
        v += [i.get("label"), i.get("help")] + [o["label"] for o in i.get("options", [])]
    for g in m["tab"]["groups"]:
        v.append(g["label"])
        v += [i["menu"] for i in g["items"] if isinstance(i, dict)]
    return sorted({t for t in v if t})


def traducciones(m: dict) -> dict:
    """La tabla `i18n`: cada datos/i18n/<idioma>.json. Falla si a uno le falta un texto del manifiesto."""
    # Nombres propios y siglas: se dejan igual en todos los idiomas.
    propios = {"DataPe", "GeoIDEP"}
    i18n = {}
    for f in sorted((RAIZ / "datos" / "i18n").glob("*.json")):
        tabla = json.loads(f.read_text(encoding="utf-8"))
        faltan = [t for t in textos_del_manifiesto(m) if t not in tabla and t not in propios]
        if faltan:
            raise SystemExit(f"{f.name}: faltan {len(faltan)} textos del manifiesto:\n  " + "\n  ".join(repr(t) for t in faltan))
        i18n[f.stem] = tabla
    return i18n


def main() -> None:
    temas = list(csv.DictReader((RAIZ / "datos" / "temas.csv").open(encoding="utf-8"), delimiter=";"))
    comandos = [
        {"id": "panel-estado", "label": "Estado del\npanel", "help": "Actualiza el panel DataPe.", "icon": "reload", "params": "{}"},
        {
            "id": "zona-departamento", "label": "Zona:\ndepartamento", "icon": "graticule",
            "help": "Usa un departamento (límite del INEI) como zona de estudio. Elígelo en la pestaña Zona del panel.",
            "params": "{\"departamento\"?: nombre (\"Cusco\") o código del INEI (\"08\")}",
        },
        {
            "id": "zona-recuadro", "label": "Zona:\nrecuadro", "icon": "g_rect",
            "help": "Usa como zona de estudio el recuadro que dibujes en el mapa (botón «Dibujar un recuadro» del panel).",
            "params": "{\"recuadro\"?: {\"bbox\": [oeste, sur, este, norte]}}",
        },
        {
            "id": "zona-seleccion", "label": "Zona:\nselección", "icon": "select_attr",
            "help": "Usa como zona de estudio los polígonos seleccionados de la capa activa (por ejemplo, un distrito).",
            "params": "{}",
        },
        {"id": "zona-quitar", "label": "Quitar\nzona", "icon": "erase", "help": "Quita la zona de estudio del mapa.", "params": "{}"},
        {
            "id": "tema", "label": "Traer\ntema", "icon": "add_data",
            "help": "Trae el tema elegido en el árbol del panel, recortado por tu zona de estudio.",
            "params": "{\"tema\"?: id del tema (\"anp\")}",
        },
        {
            "id": "servidores", "label": "Guardar\nservidores", "icon": "connection",
            "help": "Guarda en Data Sources los servidores WMS de la entidad elegida (catálogo de GeoIDEP).",
            "params": "{\"entidad\"?: sigla (\"INEI\", \"SENAMHI\", \"IGN\"…)}",
        },
        {"id": "acerca", "label": "Acerca de\nDataPe", "icon": "help", "help": "Quién hizo DataPe, de dónde vienen los datos y sus licencias.", "params": "{}"},
    ]
    for t in temas:
        comandos.append({
            "id": f"t-{t['id']}",
            "label": t["etiqueta"],
            "help": f"{t['etiqueta']} ({t['entidad']}), por WFS desde la GeoIDEP, recortado por tu zona de estudio.",
            "icon": ICONO.get(t["id"], "add_data"),
            "params": "{}",
        })

    panel = {
        "title": "DataPe",
        "icon": "logo",
        "help": "Tu zona de estudio, los temas de la GeoIDEP y sus servidores.",
        "state": "panel-estado",
        "items": [
            {"kind": "text", "id": "saludo", "label": "DataPe"},
            {
                "kind": "tabs", "id": "seccion", "command": "panel-estado", "default": "zona",
                "options": [{"id": "zona", "label": "Zona"}, {"id": "temas", "label": "Temas"},
                            {"id": "geoidep", "label": "GeoIDEP"}, {"id": "acerca", "label": "Acerca"}],
            },
            {"kind": "text", "id": "zona-texto", "label": "Tu zona de estudio"},
            {"kind": "choice", "id": "departamento", "label": "Departamento", "command": "zona-departamento",
             "help": "Elige un departamento: su límite oficial (INEI) será tu zona."},
            {"kind": "pick", "id": "recuadro", "label": "Dibujar un recuadro", "shape": "box", "command": "zona-recuadro"},
            {"kind": "button", "command": "zona-seleccion", "label": "Usar mi selección"},
            {"kind": "button", "command": "zona-quitar"},
            {"kind": "tree", "id": "temas", "label": "Temas de la GeoIDEP", "search": True, "command": "tema"},
            {"kind": "text", "id": "tema-texto", "label": "Último tema"},
            {"kind": "choice", "id": "entidad", "label": "Entidad"},
            {"kind": "button", "command": "servidores"},
            {"kind": "text", "id": "geoidep-texto", "label": "Servidores WMS"},
            {"kind": "text", "id": "acerca", "label": "Acerca de DataPe"},
        ],
    }

    grupos_cinta = [
        {"label": "Mi zona", "items": ["panel", "zona-seleccion", "zona-quitar"]},
    ]
    for gid, etiqueta, icono in GRUPOS:
        ids = [f"t-{t['id']}" for t in temas if t["grupo"] == gid]
        grupos_cinta.append({"label": etiqueta, "items": [{"menu": etiqueta, "icon": icono, "items": ids}]})
    grupos_cinta.append({"label": "GeoIDEP", "items": ["servidores", "acerca"]})

    manifiesto = {
        "id": "datape",
        "name": "DataPe",
        "version": VERSION,
        "description": (
            "Datos geoespaciales públicos del Perú para tu zona de estudio, desde la GeoIDEP: límites del INEI, "
            "áreas protegidas (SERNANP), ecosistemas (MINAM, SERFOR), red vial (MTC), sismos (IGP), peligros "
            "geológicos (INGEMMET) y concesiones, recortados por tu zona; más los servidores WMS de 28 entidades."
        ),
        "author": "Luis Ferrer (lefcgis)",
        "homepage": "https://github.com/lefcgis/DataPe",
        "license": "MIT",
        "entry": "plugin.wasm",
        "abi": 1,
        "minRustgisVersion": "0.10.0",
        "permissions": ["edit", "network"],
        "commands": comandos,
        "panel": panel,
        "tab": {"label": "DataPe", "groups": grupos_cinta},
    }
    manifiesto["i18n"] = traducciones(manifiesto)
    (RAIZ / "plugin.json").write_text(json.dumps(manifiesto, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    idiomas = ", ".join(f"{k} ({len(v)} textos)" for k, v in manifiesto["i18n"].items()) or "ninguna"
    print(f"plugin.json: versión {VERSION}, {len(comandos)} comandos, {len(temas)} temas; traducciones: {idiomas}")


if __name__ == "__main__":
    main()
