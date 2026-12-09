//! Los servidores WMS del Catálogo Nacional de Servicios Web de GeoIDEP, por entidad.
//! `datos/servidores.csv` lo escribe `scripts/actualizar_servidores.py` (solo los que respondieron).

use std::sync::OnceLock;

const CSV: &str = include_str!("../datos/servidores.csv");

#[derive(Clone, Debug, PartialEq)]
pub struct Servidor {
    pub sigla: &'static str,
    pub entidad: &'static str,
    pub titulo: &'static str,
    pub url: &'static str,
}

impl Servidor {
    /// Cómo queda guardado en las fuentes de datos de RustGIS.
    pub fn nombre_guardado(&self) -> String {
        let mut t: String = self.titulo.chars().take(120).collect();
        if t.trim().is_empty() {
            t = self.url.to_string();
        }
        format!("GeoIDEP · {} · {}", self.sigla, t.trim())
    }

    /// Los parámetros de `sources.save`.
    pub fn para_guardar(&self) -> serde_json::Value {
        serde_json::json!({"kind": "service", "address": self.url, "name": self.nombre_guardado(), "extra": {"type": "wms"}})
    }
}

pub fn servidores() -> &'static [Servidor] {
    static S: OnceLock<Vec<Servidor>> = OnceLock::new();
    S.get_or_init(|| {
        CSV.lines()
            .skip(1)
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| {
                let mut p = l.splitn(4, ';');
                Some(Servidor { sigla: p.next()?, entidad: p.next()?, titulo: p.next()?, url: p.next()?.trim() })
            })
            .collect()
    })
}

/// Las entidades con servidores: (sigla, nombre, cuántos), en orden alfabético de sigla.
pub fn entidades() -> Vec<(&'static str, &'static str, usize)> {
    let mut v: Vec<(&str, &str, usize)> = Vec::new();
    for s in servidores() {
        match v.iter_mut().find(|e| e.0 == s.sigla) {
            Some(e) => e.2 += 1,
            None => v.push((s.sigla, s.entidad, 1)),
        }
    }
    v.sort_by(|a, b| a.0.cmp(b.0));
    v
}

/// Los servidores de una entidad, por sigla (sin importar mayúsculas).
pub fn de(sigla: &str) -> Result<Vec<&'static Servidor>, String> {
    let s = sigla.trim();
    let v: Vec<_> = servidores().iter().filter(|x| x.sigla.eq_ignore_ascii_case(s)).collect();
    if v.is_empty() {
        let hay: Vec<_> = entidades().iter().map(|e| e.0).collect();
        return Err(format!("'{s}' no está en la lista de GeoIDEP; elige una de: {}", hay.join(", ")));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_lista_esta_bien_formada() {
        let s = servidores();
        assert!(s.len() > 100, "solo {} servidores", s.len());
        for x in s {
            assert!(x.url.starts_with("http") && !x.url.contains('?'), "{x:?}");
            assert!(!x.sigla.is_empty() && x.nombre_guardado().len() < 200 && x.url.len() < 2048, "{x:?}");
        }
        let mut urls: Vec<_> = s.iter().map(|x| x.url).collect();
        urls.sort();
        urls.dedup();
        assert_eq!(urls.len(), s.len(), "direcciones repetidas");
    }

    #[test]
    fn por_entidad() {
        assert!(!de("inei").unwrap().is_empty());
        assert!(de("NASA").unwrap_err().contains("INEI"));
        let p = de("IGN").unwrap()[0].para_guardar();
        assert_eq!(p["kind"], "service");
        assert_eq!(p["extra"]["type"], "wms");
        assert!(p["name"].as_str().unwrap().starts_with("GeoIDEP · IGN · "));
    }
}
