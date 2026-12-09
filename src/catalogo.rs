//! Los temas de DataPe: capas WFS de entidades públicas del Perú, registradas en el Catálogo
//! Nacional de Servicios Web de GeoIDEP. La lista vive en `datos/temas.csv`.

use std::sync::OnceLock;

const CSV: &str = include_str!("../datos/temas.csv");

/// Un tema: una capa de un servicio WFS.
#[derive(Clone, Debug, PartialEq)]
pub struct Tema {
    pub id: &'static str,
    pub grupo: &'static str,
    pub etiqueta: &'static str,
    /// Sigla de la entidad que publica el dato ("INEI").
    pub entidad: &'static str,
    /// Dirección del WFS, sin parámetros.
    pub servicio: &'static str,
    /// Nombre de la capa en el WFS (`typeNames`).
    pub capa: &'static str,
    /// Color del tema, `#RRGGBB`.
    pub color: &'static str,
}

impl Tema {
    /// El comando del tema en la cinta: `t-<id>`.
    pub fn comando(&self) -> String {
        format!("t-{}", self.id)
    }

    /// El nombre de la capa en el mapa.
    pub fn capa_en_mapa(&self) -> String {
        format!("{}{} ({})", crate::PREFIJO, self.etiqueta, self.entidad)
    }
}

/// Los grupos, en el orden del panel: (id, etiqueta).
pub const GRUPOS: [(&str, &str); 5] = [
    ("limites", "Límites y poblados"),
    ("naturaleza", "Naturaleza y territorio"),
    ("conectividad", "Conectividad"),
    ("riesgos", "Riesgos"),
    ("recursos", "Recursos"),
];

pub fn temas() -> &'static [Tema] {
    static T: OnceLock<Vec<Tema>> = OnceLock::new();
    T.get_or_init(|| {
        CSV.lines()
            .skip(1)
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| {
                let mut p = l.split(';');
                Some(Tema {
                    id: p.next()?,
                    grupo: p.next()?,
                    etiqueta: p.next()?,
                    entidad: p.next()?,
                    servicio: p.next()?,
                    capa: p.next()?,
                    color: p.next()?.trim(),
                })
            })
            .collect()
    })
}

/// El tema de un id (`anp`) o de un comando (`t-anp`).
pub fn tema(id: &str) -> Option<&'static Tema> {
    let id = id.strip_prefix("t-").unwrap_or(id);
    temas().iter().find(|t| t.id == id)
}

pub fn del_grupo(grupo: &str) -> impl Iterator<Item = &'static Tema> + use<'_> {
    temas().iter().filter(move |t| t.grupo == grupo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_lista_esta_bien_formada() {
        let t = temas();
        assert_eq!(t.len(), 19);
        let mut ids: Vec<_> = t.iter().map(|x| x.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), t.len(), "ids repetidos");
        for x in t {
            assert!(GRUPOS.iter().any(|(g, _)| *g == x.grupo), "{x:?}");
            assert!(x.servicio.starts_with("https://") && !x.servicio.contains('?'), "{x:?}");
            assert!(x.color.len() == 7 && x.color.starts_with('#'), "{x:?}");
            assert!(x.capa.contains(':'), "{x:?}");
            assert!(x.id.chars().all(|c| c.is_ascii_lowercase() || c == '-'), "{x:?}");
        }
        assert!(GRUPOS.iter().all(|(g, _)| del_grupo(g).count() > 0));
    }

    #[test]
    fn buscar_por_id_o_comando() {
        assert_eq!(tema("anp").unwrap().entidad, "SERNANP");
        assert_eq!(tema("t-distritos").unwrap().capa, "Interoperabilidad:ig_distrito");
        assert!(tema("nada").is_none());
        assert_eq!(tema("anp").unwrap().capa_en_mapa(), "DataPe · Áreas naturales protegidas (SERNANP)");
    }
}
