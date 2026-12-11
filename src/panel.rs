//! El panel de DataPe: una fila de pestañas (Zona, Temas, GeoIDEP, Acerca) que muestra solo los
//! elementos de la pestaña elegida.

/// Las pestañas: (id, etiqueta).
pub const SECCIONES: [(&str, &str); 4] = [("zona", "Zona"), ("temas", "Temas"), ("geoidep", "GeoIDEP"), ("acerca", "Acerca")];

/// Los elementos de cada pestaña (los ids de `plugin.json`). `saludo` y `seccion` se ven siempre.
pub const ELEMENTOS: [(&str, &[&str]); 4] = [
    ("zona", &["zona-texto", "departamento", "recuadro", "zona-seleccion", "zona-quitar"]),
    ("temas", &["temas", "tema-texto"]),
    ("geoidep", &["entidad", "servidores", "geoidep-texto"]),
    ("acerca", &["acerca"]),
];

/// La pestaña pedida, o `zona` si no es una de ellas.
pub fn seccion(pedida: Option<&str>) -> &'static str {
    SECCIONES.iter().map(|s| s.0).find(|s| Some(*s) == pedida).unwrap_or("zona")
}

/// Qué elementos mostrar y cuáles ocultar para la pestaña `s`: (id, visible).
pub fn visibilidad(s: &str) -> Vec<(&'static str, bool)> {
    ELEMENTOS.iter().flat_map(|(sec, ids)| ids.iter().map(move |id| (*id, *sec == s))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFIESTO: &str = include_str!("../plugin.json");

    #[test]
    fn pestanas() {
        assert_eq!(seccion(Some("temas")), "temas");
        assert_eq!(seccion(Some("otra")), "zona");
        assert_eq!(seccion(None), "zona");
        let v = visibilidad("temas");
        assert!(v.contains(&("temas", true)) && v.contains(&("departamento", false)));
    }

    #[test]
    fn el_manifiesto_tiene_cada_elemento() {
        let m: serde_json::Value = serde_json::from_str(MANIFIESTO).unwrap();
        let items = m["panel"]["items"].as_array().unwrap();
        let id_de = |i: &serde_json::Value| i["id"].as_str().or(i["command"].as_str()).unwrap().to_string();
        let ids: Vec<String> = items.iter().map(id_de).collect();
        for (_, es) in ELEMENTOS {
            for e in es {
                assert!(ids.iter().any(|i| i == e), "falta {e} en plugin.json");
            }
        }
        let opciones: Vec<&str> = items.iter().find(|i| i["id"] == "seccion").unwrap()["options"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["id"].as_str().unwrap())
            .collect();
        assert_eq!(opciones, SECCIONES.iter().map(|s| s.0).collect::<Vec<_>>());
    }
}
