//! El idioma de la interfaz: RustGIS lo manda en cada pedido (`lang`) y traduce por su cuenta lo
//! que está escrito en `plugin.json`; los mensajes que DataPe arma al correr se traducen aquí, con
//! la misma tabla `i18n` del manifiesto. Sin traducción, el texto queda en español.

use std::cell::RefCell;

use serde_json::{Map, Value};

const MANIFIESTO: &str = include_str!("../plugin.json");

/// Las traducciones de un idioma: texto en español → texto traducido.
#[derive(Default)]
pub struct Tabla(Map<String, Value>);

impl Tabla {
    /// La tabla de `lang` en el `i18n` de `manifiesto`: el código exacto (`pt-BR`), luego el
    /// idioma sin región (`pt`), luego cualquier región suya. Vacía si no hay ninguna.
    pub fn de(manifiesto: &str, lang: &str) -> Self {
        let base_de = |l: &str| l.split(['-', '_']).next().unwrap_or(l).to_ascii_lowercase();
        let base = base_de(lang);
        let m: Value = serde_json::from_str(manifiesto).unwrap_or(Value::Null);
        let Some(i18n) = m.get("i18n").and_then(Value::as_object) else {
            return Self::default();
        };
        let busca = |quiere: &dyn Fn(&str) -> bool| i18n.iter().find(|(k, _)| quiere(k)).and_then(|(_, t)| t.as_object()).cloned();
        Self(
            busca(&|k| k.eq_ignore_ascii_case(lang))
                .or_else(|| busca(&|k| k.eq_ignore_ascii_case(&base)))
                .or_else(|| busca(&|k| base_de(k) == base))
                .unwrap_or_default(),
        )
    }

    /// `s` traducido (o tal cual), sin rellenar.
    pub fn texto<'a>(&'a self, s: &'a str) -> &'a str {
        self.0.get(s).and_then(Value::as_str).filter(|t| !t.is_empty()).unwrap_or(s)
    }

    /// `s` traducido, con cada `{nombre}` de `args` rellenado.
    pub fn t(&self, s: &str, args: &[(&str, &str)]) -> String {
        args.iter().fold(self.texto(s).to_string(), |texto, (nombre, valor)| texto.replace(&format!("{{{nombre}}}"), valor))
    }
}

thread_local! {
    /// La tabla del último idioma pedido: el manifiesto se lee una vez por idioma, no por texto.
    static ULTIMA: RefCell<Option<(String, Tabla)>> = const { RefCell::new(None) };
}

/// `s` en el idioma `lang`, con `args` rellenados.
pub fn t(lang: &str, s: &str, args: &[(&str, &str)]) -> String {
    ULTIMA.with(|u| {
        let mut u = u.borrow_mut();
        if u.as_ref().is_none_or(|(l, _)| l != lang) {
            *u = Some((lang.to_string(), Tabla::de(MANIFIESTO, lang)));
        }
        u.as_ref().map(|(_, tabla)| tabla.t(s, args)).unwrap_or_else(|| s.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalogo, textos};

    #[test]
    fn el_idioma_se_elige_por_codigo() {
        let m = r#"{"i18n": {"pt": {"Hola {n}": "Olá {n}", "Vacío": ""}, "de-AT": {"Hola {n}": "Servus {n}"}}}"#;
        assert_eq!(Tabla::de(m, "pt").t("Hola {n}", &[("n", "Ana")]), "Olá Ana");
        assert_eq!(Tabla::de(m, "pt-BR").t("Hola {n}", &[("n", "Ana")]), "Olá Ana");
        assert_eq!(Tabla::de(m, "de").t("Hola {n}", &[("n", "Ana")]), "Servus Ana");
        // Sin traducción, o con una vacía: el español.
        assert_eq!(Tabla::de(m, "es").t("Hola {n}", &[("n", "Ana")]), "Hola Ana");
        assert_eq!(Tabla::de(m, "pt").t("Vacío", &[]), "Vacío");
        assert_eq!(Tabla::de("no es json", "pt").t("Hola", &[]), "Hola");
    }

    /// Las llaves `{nombre}` de un texto, en orden alfabético.
    fn llaves(s: &str) -> Vec<String> {
        let mut v: Vec<String> = s
            .split('{')
            .skip(1)
            .filter_map(|p| p.split_once('}').map(|(n, _)| n))
            .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_lowercase()))
            .map(str::to_string)
            .collect();
        v.sort();
        v
    }

    #[test]
    fn todo_esta_en_portugues() {
        let pt = Tabla::de(MANIFIESTO, "pt");
        let de_los_temas = catalogo::temas().iter().map(|t| t.etiqueta).chain(catalogo::GRUPOS.iter().map(|g| g.1));
        for s in textos::TODOS.into_iter().chain(de_los_temas) {
            let traducido = pt.0.get(s).and_then(Value::as_str).unwrap_or_else(|| panic!("falta en datos/i18n/pt.json: {s:?}"));
            assert!(!traducido.trim().is_empty(), "vacío: {s:?}");
            assert_eq!(llaves(s), llaves(traducido), "las llaves no coinciden en {s:?}");
        }
        assert_eq!(t("pt", textos::ZONA_QUITADA, &[]), pt.texto(textos::ZONA_QUITADA));
        assert_ne!(t("pt", textos::ZONA_QUITADA, &[]), textos::ZONA_QUITADA);
        assert_eq!(t("es", textos::ZONA_QUITADA, &[]), textos::ZONA_QUITADA);
    }
}
