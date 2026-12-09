"""Regenera datos/servidores.csv desde el Catálogo Nacional de Servicios Web de GeoIDEP.

Uso (desde la carpeta del plugin):

    python3 scripts/actualizar_servidores.py

Qué hace:
1. Descarga la sección "Servicio de visualización de mapas (WMS)" del catálogo
   (https://www.geoidep.gob.pe/catalogo-nacional-de-servicios-web/servicio-de-visualizacion-wms).
2. Lee cada ficha: entidad, estado (DISPONIBLE / EN MANTENIMIENTO) y los enlaces OGC:WMS.
3. Junta los enlaces de GeoServer por espacio de trabajo (`.../geoserver/<ws>/ows`), para no
   guardar un servidor por cada capa.
4. Pide el GetCapabilities de cada dirección y deja solo las que responden.
5. Escribe `datos/servidores.csv`: sigla;entidad;titulo;url

Solo usa la biblioteca estándar de Python.
"""

from __future__ import annotations

import concurrent.futures as cf
import html
import re
import sys
import urllib.parse
import urllib.request
from collections import defaultdict
from pathlib import Path

CATALOGO = "https://www.geoidep.gob.pe/catalogo-nacional-de-servicios-web/servicio-de-visualizacion-wms"
AGENTE = {"User-Agent": "DataPe-catalogo/0.1 (+https://github.com/lefcgis/DataPe)"}
SALIDA = Path(__file__).resolve().parent.parent / "datos" / "servidores.csv"

# Siglas de las entidades (el catálogo solo trae el nombre completo).
SIGLAS = {
    "SERVICIO NACIONAL DE METEOROLOGÍA E HIDROLOGÍA": "SENAMHI",
    "ORGANISMO DE EVALUACIÓN Y FISCALIZACIÓN AMBIENTAL": "OEFA",
    "INSTITUTO GEOGRÁFICO NACIONAL": "IGN",
    "ORGANISMO DE SUPERVISIÓN DE LOS RECURSOS FORESTALES Y DE FAUNA SILVESTRE": "OSINFOR",
    "ORGANISMO TÉCNICO DE LA ADMINISTRACIÓN DE LOS SERVICIOS DE SANEAMIENTO": "OTASS",
    "PROYECTO ESPECIAL CHAVIMOCHIC": "CHAVIMOCHIC",
    "INSTITUTO GEOFÍSICO DEL PERU": "IGP",
    "MINISTERIO DEL AMBIENTE": "MINAM",
    "GOBIERNO REGIONAL DEL DEPARTAMENTO DE UCAYALI": "GORE UCAYALI",
    "COMISIÓN NACIONAL PARA EL DESARROLLO Y VIDA SIN DROGAS": "DEVIDA",
    "ORGANISMO SUPERVISOR DE LA INVERSIÓN EN ENERGÍA Y MINERÍA": "OSINERGMIN",
    "SERVICIO NACIONAL FORESTAL Y DE FAUNA SILVESTRE": "SERFOR",
    "INSTITUTO NACIONAL DE ESTADÍSTICA E INFORMÁTICA": "INEI",
    "MINISTERIO DE DESARROLLO AGRARIO Y RIEGO": "MIDAGRI",
    "ORGANISMO DE FOCALIZACIÓN E INFORMACIÓN SOCIAL": "OFIS",
    "SUPERINTENDENCIA NACIONAL DE LOS REGISTROS PÚBLICOS": "SUNARP",
    "MINISTERIO DE ENERGÍA Y MINAS": "MINEM",
    "SERVICIO NACIONAL DE ÁREAS NATURALES PROTEGIDAS POR EL ESTADO": "SERNANP",
    "INSTITUTO CATASTRAL DE LIMA": "ICL",
    "MINISTERIO DEL INTERIOR": "MININTER",
    "INSTITUTO NACIONAL DE DEFENSA CIVIL": "INDECI",
    "MUNICIPALIDAD DISTRITAL DE ATE - VITARTE": "MUNI ATE",
    "MUNICIPALIDAD DISTRITAL DE LA MOLINA": "MUNI LA MOLINA",
    "MUNICIPALIDAD DISTRITAL DE MAGDALENA DEL MAR": "MUNI MAGDALENA",
    "CENTRO NACIONAL DE PLANEAMIENTO ESTRATÉGICO": "CEPLAN",
    "MINISTERIO DE TRANSPORTES Y COMUNICACIONES": "MTC",
    "MINISTERIO DE CULTURA": "CULTURA",
    "INSTITUTO DE INVESTIGACIONES DE LA AMAZONIA PERUANA": "IIAP",
    "AUTORIDAD NACIONAL DE SANIDAD E INOCUIDAD EN PESCA Y ACUICULTURA": "SANIPES",
    "AUTORIDAD NACIONAL DEL AGUA": "ANA",
}

ESTADOS = ("DISPONIBLE", "NO DISPONIBLE", "INACTIVO", "EN MANTENIMIENTO")


def leer(url: str, limite: int, espera: int) -> str:
    pedido = urllib.request.Request(url, headers=AGENTE)
    with urllib.request.urlopen(pedido, timeout=espera) as r:
        return r.read(limite).decode("utf-8", "ignore")


def fichas(pagina: str) -> list[dict]:
    """Las fichas del catálogo: entidad, estado, tipo de enlace, nombre y dirección."""
    pagina = re.sub(r"<script.*?</script>", "", pagina, flags=re.S)
    piezas = re.split(r'(<button[^>]*data-copy-url="[^"]*"[^>]*>|<[^>]+>)', pagina)
    secuencia: list[tuple] = []
    for p in piezas:
        m = re.match(r'<button[^>]*data-copy-url="([^"]*)"[^>]*data-copy-label="([^"]*)"', p)
        if m:
            secuencia.append(("U", html.unescape(m.group(1)), html.unescape(m.group(2))))
            continue
        if p.startswith("<"):
            continue
        texto = html.unescape(re.sub(r"\s+", " ", p)).strip()
        if texto:
            secuencia.append(("T", texto))
    salida, entidad, estado = [], None, None
    for i, s in enumerate(secuencia):
        if s[0] == "T" and s[1] in ESTADOS:
            estado = s[1]
            entidad = secuencia[i - 1][1] if i and secuencia[i - 1][0] == "T" else None
        elif s[0] == "U":
            salida.append({"entidad": entidad, "estado": estado, "tipo": s[2], "url": s[1]})
    return salida


def base_wms(url: str) -> str:
    """La dirección sin parámetros; las de GeoServer, por espacio de trabajo."""
    u = url.split("?")[0].strip()
    m = re.match(r"(https?://[^/]+/geoserver)/([^/]+)/(?:[^/]+/)?(?:wms|ows)$", u, re.I)
    if m:
        u = f"{m.group(1)}/{m.group(2)}/ows"
    return urllib.parse.quote(u, safe=":/%")


def nombre_legible(titulo: str, url: str) -> str:
    """El nombre del servicio sacado de la dirección (el espacio de trabajo de GeoServer o el
    MapServer de ArcGIS), con el título del servidor cuando dice algo más que "WMS"."""
    u = urllib.parse.unquote(url)
    m = re.search(r"/geoserver/([^/]+)/ows$", u) or re.search(r"/services/(?:[^/]+/)*([^/]+)/MapServer/WMSServer$", u, re.I)
    servicio = m.group(1).replace("_", " ") if m else u.split("//")[-1].split("/")[0]
    generico = not titulo or re.search(r"web map service|^wms$|geoserver", titulo, re.I)
    nombre = servicio if generico or titulo.lower() == servicio.lower() else f"{titulo} ({servicio})"
    return nombre.replace(";", ",").strip()


def probar(item: tuple[str, str]) -> tuple[str, str, str] | None:
    entidad, url = item
    try:
        t = leer(f"{url}?service=WMS&request=GetCapabilities", 300_000, 30)
    except Exception:
        return None
    if not re.search(r"WMS_Capabilities|WMT_MS_Capabilities", t):
        return None
    titulo = re.search(r"<Service>.*?<Title>([^<]*)", t, re.S)
    return entidad, html.unescape(titulo.group(1).strip()) if titulo else "", url


def main() -> int:
    print("Descargando el catálogo de GeoIDEP (puede tardar un minuto)…")
    todas = fichas(leer(CATALOGO, 60_000_000, 180))
    por_entidad: dict[str, set[str]] = defaultdict(set)
    for f in todas:
        if f["tipo"] == "OGC:WMS" and f["estado"] == "DISPONIBLE" and f["entidad"]:
            por_entidad[f["entidad"]].add(base_wms(f["url"]))
    pares = [(e, u) for e, us in por_entidad.items() for u in sorted(us)]
    print(f"{len(pares)} direcciones WMS de {len(por_entidad)} entidades; probando cuáles responden…")
    with cf.ThreadPoolExecutor(32) as ex:
        vivos = [r for r in ex.map(probar, pares) if r]
    filas = []
    for entidad, titulo, url in vivos:
        sigla = SIGLAS.get(entidad)
        if not sigla:
            print(f"  (sin sigla, se omite) {entidad}")
            continue
        filas.append((sigla, entidad.title(), nombre_legible(titulo, url), url))
    filas.sort()
    SALIDA.write_text(
        "sigla;entidad;titulo;url\n" + "".join(";".join(f) + "\n" for f in filas), encoding="utf-8"
    )
    print(f"Listo: {len(filas)} servidores en {SALIDA}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
