//! Los comandos de DataPe: lo que hace cada botón, hablando con RustGIS.

use rustgis_plugin::{Node, Panel, Request, Value, host, json};

use crate::{PREFIJO, ROJO, ZONA, catalogo, idioma, panel, servidores, textos, zona};

/// La clave de los ajustes del plugin donde se guarda la descripción de la zona.
const AJUSTE_ZONA: &str = "zona";
/// La clave que dice que ya se mostró la bienvenida.
const AJUSTE_VISTO: &str = "bienvenida-vista";

fn manejar(req: Request) -> Result<Value, String> {
    let id = req.id.as_str();
    match id {
        "panel-estado" => estado(&req),
        "zona-departamento" => zona_departamento(&req),
        "zona-recuadro" => zona_recuadro(&req),
        "zona-seleccion" => zona_seleccion(&req),
        "zona-quitar" => zona_quitar(&req),
        "tema" => match req.panel_str("temas").or_else(|| req.str("tema")) {
            Some(t) if catalogo::tema(t).is_some() => traer_tema(&req, catalogo::tema(t).unwrap()),
            Some(g) if catalogo::GRUPOS.iter().any(|(id, _)| *id == g) => Ok(json!({})), // abrió un grupo
            Some(t) => Err(tr(&req, textos::NO_ES_TEMA, &[("tema", t)])),
            None => Err(tr(&req, textos::ELIGE_TEMA, &[])),
        },
        "servidores" => guardar_servidores(&req),
        "acerca" => {
            avisar(acerca(&req).lines().next().unwrap_or_default());
            Ok(respuesta(&req, Panel::new().value("seccion", "acerca"), json!({}), Some("acerca")))
        }
        t if t.starts_with("t-") => traer_tema(&req, catalogo::tema(t).ok_or_else(|| tr(&req, textos::TEMA_DESCONOCIDO, &[("tema", t)]))?),
        otro => Err(tr(&req, textos::SIN_COMANDO, &[("comando", otro)])),
    }
}

rustgis_plugin::export!(manejar);

// ---------------------------------------------------------------------------------------------
// Ayudas

/// `s` en el idioma de la interfaz, con `args` rellenados.
fn tr(req: &Request, s: &str, args: &[(&str, &str)]) -> String {
    idioma::t(&req.lang, s, args)
}

/// El texto de «Acerca», con la versión.
fn acerca(req: &Request) -> String {
    tr(req, textos::ACERCA, &[("version", env!("CARGO_PKG_VERSION"))])
}

fn avisar(texto: &str) {
    host::notify(texto);
}

fn capas() -> Result<Vec<Value>, String> {
    Ok(host::layers()?.as_array().cloned().unwrap_or_default())
}

fn capa(nombre: &str) -> Result<Option<Value>, String> {
    Ok(capas()?.into_iter().find(|l| l["name"].as_str() == Some(nombre)))
}

/// Quita del mapa las capas con estos nombres que existan.
fn quitar(nombres: &[&str]) -> Result<(), String> {
    let hay = capas()?;
    let fuera: Vec<&str> = nombres.iter().copied().filter(|n| hay.iter().any(|l| l["name"].as_str() == Some(n))).collect();
    if !fuera.is_empty() {
        host::run("layer.remove", json!({"layer": fuera}))?;
    }
    Ok(())
}

/// El rectángulo `[oeste, sur, este, norte]` de la zona, o el aviso de que falta.
fn rectangulo_de_zona(req: &Request) -> Result<[f64; 4], String> {
    let z = capa(ZONA)?.ok_or_else(|| tr(req, textos::SIN_ZONA, &[]))?;
    let e: Vec<f64> = z["extent"].as_array().map(|a| a.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
    match e[..] {
        [o, s, es, n] => Ok([o, s, es, n]),
        _ => Err(tr(req, textos::ZONA_SIN_BORDES, &[])),
    }
}

fn ajustes() -> Value {
    host::call("host.settings", json!({})).unwrap_or_else(|_| json!({}))
}

fn guardar_ajustes(valores: Value) {
    let _ = host::call("host.setSettings", json!({"values": valores}));
}

/// Pinta una capa: polígonos semitransparentes con borde; líneas y puntos con el color lleno.
fn pintar(nombre: &str, color: &str) {
    let geometria = capa(nombre).ok().flatten().and_then(|l| l["geometry"].as_str().map(str::to_string)).unwrap_or_default();
    if geometria.contains("Polygon") {
        let _ = host::run("layer.color", json!({"layer": nombre, "color": format!("{color}59")}));
        let _ = host::run("layer.outline", json!({"layer": nombre, "color": color, "width": 1.2}));
    } else {
        let _ = host::run("layer.color", json!({"layer": nombre, "color": color}));
    }
}

/// Deja la capa `nueva` como la zona de estudio: reemplaza la anterior, la pinta y acerca el mapa.
fn instalar_zona(req: &Request, nueva: &Value, descripcion: &str) -> Result<Value, String> {
    if nueva.as_str() != Some(ZONA) {
        quitar(&[ZONA])?;
        host::run("layer.rename", json!({"layer": nueva, "name": ZONA}))?;
    }
    let _ = host::run("layer.color", json!({"layer": ZONA, "color": format!("{ROJO}1F")}));
    let _ = host::run("layer.outline", json!({"layer": ZONA, "color": ROJO, "width": 2.5}));
    host::run("layer.zoomTo", json!({"layer": ZONA}))?;
    let b = rectangulo_de_zona(req)?;
    let texto = format!("{descripcion}\n≈ {}", zona::medidas_texto(b));
    guardar_ajustes(json!({(AJUSTE_ZONA): texto}));
    avisar(&tr(req, textos::ZONA_LISTA, &[("zona", descripcion)]));
    Ok(respuesta(req, Panel::new().text("zona-texto", &texto), json!({"zona": ZONA, "bbox": b}), None))
}

/// La descripción de la zona para el panel.
fn texto_de_zona(req: &Request) -> String {
    if capa(ZONA).ok().flatten().is_none() {
        return tr(req, textos::ZONA_VACIA, &[]);
    }
    ajustes()[AJUSTE_ZONA].as_str().map(str::to_string).unwrap_or_else(|| tr(req, textos::ZONA_EN_MAPA, &[]))
}

/// Una respuesta con el panel: los elementos de la pestaña (la elegida, o `forzar`) a la vista.
fn respuesta(req: &Request, mut p: Panel, mut cuerpo: Value, forzar: Option<&str>) -> Value {
    let s = panel::seccion(forzar.or_else(|| req.panel_str("seccion")));
    for (id, visible) in panel::visibilidad(s) {
        p = p.visible(id, visible);
    }
    if cuerpo.get("panel").is_none() {
        cuerpo = p.answer(cuerpo);
    }
    cuerpo
}

// ---------------------------------------------------------------------------------------------
// El panel

/// Lo que el panel muestra al abrirse o al cambiar de pestaña.
fn estado(req: &Request) -> Result<Value, String> {
    let primera_vez = ajustes()[AJUSTE_VISTO].as_bool() != Some(true);
    if primera_vez {
        avisar(&tr(req, textos::SALUDO_BARRA, &[]));
        guardar_ajustes(json!({(AJUSTE_VISTO): true}));
    }
    let arbol: Vec<Node> = catalogo::GRUPOS
        .iter()
        .map(|(g, etiqueta)| {
            let hijos: Vec<Node> =
                catalogo::del_grupo(g).map(|t| Node::new(t.id, format!("{} · {}", tr(req, t.etiqueta, &[]), t.entidad))).collect();
            Node::new(*g, tr(req, etiqueta, &[])).count(hijos.len() as u64).children(hijos)
        })
        .collect();
    let entidades: Vec<Node> = servidores::entidades().into_iter().map(|(s, n, k)| Node::new(s, format!("{s} — {n} ({k})"))).collect();
    let deps: Vec<Node> = zona::DEPARTAMENTOS.iter().map(|(c, n)| Node::new(*c, *n)).collect();
    let p = Panel::new()
        .text("saludo", tr(req, textos::BIENVENIDA, &[]))
        .text("zona-texto", texto_de_zona(req))
        .options("departamento", deps)
        .nodes("temas", arbol)
        .options("entidad", entidades)
        .text("geoidep-texto", tr(req, textos::AYUDA_GEOIDEP, &[]))
        .text("acerca", acerca(req));
    Ok(respuesta(req, p, json!({}), None))
}

// ---------------------------------------------------------------------------------------------
// La zona de estudio

fn zona_departamento(req: &Request) -> Result<Value, String> {
    let pedido =
        req.str("departamento").or_else(|| req.panel_str("departamento")).ok_or_else(|| tr(req, textos::ELIGE_DEPARTAMENTO, &[]))?;
    let (ccdd, nombre) = zona::departamento(pedido).map_err(|_| tr(req, textos::NO_ES_DEPARTAMENTO, &[("texto", pedido.trim())]))?;
    let provisional = format!("{PREFIJO}Zona (llegando)");
    let r = host::run("layer.addUrl", json!({"url": zona::url_departamento(ccdd), "name": provisional, "zoom": false}))?;
    if r.get("pending").is_some() {
        // RustGIS descarga el límite y vuelve a correr este comando cuando llega.
        return Ok(json!({}));
    }
    let nueva = r.get("layer").cloned().unwrap_or_else(|| Value::String(provisional.clone()));
    instalar_zona(req, &nueva, &tr(req, textos::ZONA_DEPARTAMENTO, &[("nombre", nombre)]))
}

fn zona_recuadro(req: &Request) -> Result<Value, String> {
    let v = req
        .params
        .get("recuadro")
        .or_else(|| req.panel.get("recuadro"))
        .filter(|v| !v.is_null())
        .ok_or_else(|| tr(req, textos::PULSA_RECUADRO, &[]))?;
    // Los errores de `zona::recuadro` son textos de `textos`: se traducen tal cual.
    let b = zona::recuadro(v).map_err(|e| tr(req, &e, &[]))?;
    let (a, h) = zona::medidas_km(b);
    if a * h > 400_000.0 {
        return Err(tr(req, textos::RECUADRO_GRANDE, &[("medidas", &zona::medidas_texto(b))]));
    }
    quitar(&[ZONA])?;
    host::add_layer(ZONA, zona::poligono_de(b, "Recuadro dibujado"))?;
    instalar_zona(req, &Value::String(ZONA.into()), &tr(req, textos::ZONA_RECUADRO, &[]))
}

fn zona_seleccion(req: &Request) -> Result<Value, String> {
    let ls = capas()?;
    let activa = ls.iter().find(|l| l["active"].as_bool() == Some(true)).ok_or_else(|| tr(req, textos::SIN_CAPA_ACTIVA, &[]))?;
    let nombre = activa["name"].as_str().unwrap_or_default().to_string();
    if nombre == ZONA {
        return Err(tr(req, textos::YA_ES_ZONA, &[]));
    }
    if !activa["geometry"].as_str().is_some_and(|g| g.contains("Polygon")) {
        return Err(tr(req, textos::NO_ES_POLIGONOS, &[("capa", &nombre)]));
    }
    let n = activa["selected"].as_u64().unwrap_or(0);
    if n == 0 {
        return Err(tr(req, textos::NADA_SELECCIONADO, &[("capa", &nombre)]));
    }
    let r = host::run("select.layerFromSelection", json!({"layer": nombre}))?;
    let nueva = r.get("layer").cloned().ok_or_else(|| tr(req, textos::SIN_CAPA_SELECCION, &[]))?;
    let que = if n == 1 {
        tr(req, textos::UN_POLIGONO, &[("capa", &nombre)])
    } else {
        tr(req, textos::VARIOS_POLIGONOS, &[("n", &n.to_string()), ("capa", &nombre)])
    };
    instalar_zona(req, &nueva, &que)
}

fn zona_quitar(req: &Request) -> Result<Value, String> {
    quitar(&[ZONA])?;
    guardar_ajustes(json!({(AJUSTE_ZONA): null}));
    avisar(&tr(req, textos::ZONA_QUITADA, &[]));
    Ok(respuesta(req, Panel::new().text("zona-texto", tr(req, textos::ZONA_VACIA, &[])).value("recuadro", Value::Null), json!({}), None))
}

// ---------------------------------------------------------------------------------------------
// Los temas

fn traer_tema(req: &Request, t: &catalogo::Tema) -> Result<Value, String> {
    let caja = rectangulo_de_zona(req)?;
    // El nombre de la capa queda en español (es su identidad en el mapa); los mensajes, traducidos.
    let etiqueta = tr(req, t.etiqueta, &[]);
    let final_ = t.capa_en_mapa();
    let bruta = format!("{final_} (descarga)");
    let r = host::run("service.add", json!({"url": t.servicio, "type": "wfs", "layer": t.capa, "name": bruta, "bbox": caja}))
        .map_err(|e| tr(req, textos::TEMA_NO_RESPONDE, &[("tema", &etiqueta), ("entidad", t.entidad), ("error", &e)]))?;
    if r.get("pending").is_some() {
        // RustGIS lee el servicio aparte y vuelve a correr este comando con la capa ya en el mapa.
        return Ok(json!({}));
    }
    let bruta_ref = r.get("layer").cloned().unwrap_or_else(|| Value::String(bruta.clone()));
    let bruta_nombre = bruta_ref.as_str().unwrap_or(&bruta).to_string();
    let leidas = capas()?
        .iter()
        .find(|l| l["name"].as_str() == Some(bruta_nombre.as_str()) || l["id"] == bruta_ref)
        .and_then(|l| l["features"].as_u64())
        .or_else(|| r["features"].as_u64())
        .unwrap_or(0);
    if leidas == 0 {
        let _ = host::run("layer.remove", json!({"layer": [bruta_ref]}));
        let _ = host::run("table.remove", json!({"table": bruta}));
        avisar(&tr(req, textos::TEMA_SIN_DATOS, &[("tema", &etiqueta), ("entidad", t.entidad)]));
        let msg = tr(req, textos::TEMA_SIN_DATOS_PANEL, &[("tema", &etiqueta)]);
        return Ok(respuesta(req, Panel::new().text("tema-texto", msg), json!({"features": 0}), None));
    }
    let rec = host::run("gp.run", json!({"tool": "clip", "params": {"input": bruta_ref, "clip": ZONA}}))?;
    let recortada = rec.get("layer").cloned().ok_or_else(|| tr(req, textos::SIN_RECORTE, &[]))?;
    let _ = host::run("layer.remove", json!({"layer": [bruta_ref]}));
    quitar(&[&final_])?;
    host::run("layer.rename", json!({"layer": recortada, "name": final_}))?;
    let quedan = capa(&final_)?.and_then(|l| l["features"].as_u64()).unwrap_or(0);
    if quedan == 0 {
        quitar(&[&final_])?;
        let msg = tr(req, textos::TEMA_FUERA, &[("tema", &etiqueta), ("n", &leidas.to_string()), ("entidad", t.entidad)]);
        avisar(&msg);
        return Ok(respuesta(req, Panel::new().text("tema-texto", msg), json!({"features": 0}), None));
    }
    pintar(&final_, t.color);
    let msg = if quedan == 1 {
        tr(req, textos::TEMA_UNO, &[("tema", &etiqueta), ("entidad", t.entidad)])
    } else {
        tr(req, textos::TEMA_VARIOS, &[("tema", &etiqueta), ("n", &quedan.to_string()), ("entidad", t.entidad)])
    };
    avisar(&msg);
    Ok(respuesta(req, Panel::new().text("tema-texto", msg), json!({"layer": final_, "features": quedan}), None))
}

// ---------------------------------------------------------------------------------------------
// Los servidores de GeoIDEP

fn guardar_servidores(req: &Request) -> Result<Value, String> {
    let sigla = req.str("entidad").or_else(|| req.panel_str("entidad")).ok_or_else(|| tr(req, textos::ELIGE_ENTIDAD, &[]))?;
    let lista = servidores::de(sigla).map_err(|_| {
        let hay: Vec<_> = servidores::entidades().iter().map(|e| e.0).collect();
        tr(req, textos::NO_ESTA_ENTIDAD, &[("sigla", sigla.trim()), ("lista", &hay.join(", "))])
    })?;
    let mut bien = 0;
    let mut fallas = Vec::new();
    for s in &lista {
        match host::run("sources.save", s.para_guardar()) {
            Ok(_) => bien += 1,
            Err(e) => fallas.push(format!("{}: {e}", s.titulo)),
        }
    }
    let msg = if fallas.is_empty() {
        tr(req, textos::SERVIDORES_GUARDADOS, &[("n", &bien.to_string()), ("sigla", lista[0].sigla)])
    } else {
        tr(req, textos::SERVIDORES_FALLAS, &[("n", &bien.to_string()), ("total", &lista.len().to_string()), ("fallas", &fallas.join("; "))])
    };
    avisar(&msg);
    Ok(respuesta(req, Panel::new().text("geoidep-texto", &msg), json!({"saved": bien}), None))
}
