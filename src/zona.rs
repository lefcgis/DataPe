//! La zona de estudio: la capa de polígonos que recorta todo lo que DataPe trae.

use serde_json::{Value, json};

/// Los departamentos del INEI (`ccdd`, nombre), en el orden de su código.
pub const DEPARTAMENTOS: [(&str, &str); 25] = [
    ("01", "Amazonas"),
    ("02", "Áncash"),
    ("03", "Apurímac"),
    ("04", "Arequipa"),
    ("05", "Ayacucho"),
    ("06", "Cajamarca"),
    ("07", "Callao"),
    ("08", "Cusco"),
    ("09", "Huancavelica"),
    ("10", "Huánuco"),
    ("11", "Ica"),
    ("12", "Junín"),
    ("13", "La Libertad"),
    ("14", "Lambayeque"),
    ("15", "Lima"),
    ("16", "Loreto"),
    ("17", "Madre de Dios"),
    ("18", "Moquegua"),
    ("19", "Pasco"),
    ("20", "Piura"),
    ("21", "Puno"),
    ("22", "San Martín"),
    ("23", "Tacna"),
    ("24", "Tumbes"),
    ("25", "Ucayali"),
];

/// El WFS del INEI con los límites departamentales.
const INEI_DEPARTAMENTOS: &str = "https://geoespacial.inei.gob.pe/Interoperabilidad/ig_departamento/wfs";

/// Sin tildes y en minúsculas, para comparar nombres.
pub fn simple(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            c => c,
        })
        .collect()
}

/// Un departamento por código ("08", "8") o por nombre ("cusco", "Áncash").
pub fn departamento(texto: &str) -> Result<(&'static str, &'static str), String> {
    let t = simple(texto);
    let codigo = if t.len() == 1 && t.chars().all(|c| c.is_ascii_digit()) { format!("0{t}") } else { t.clone() };
    DEPARTAMENTOS
        .iter()
        .find(|(c, n)| *c == codigo || simple(n) == t)
        .copied()
        .ok_or_else(|| format!("'{}' no es un departamento del Perú (usa el nombre, como Cusco, o el código del INEI, como 08)", texto.trim()))
}

/// El pedido GeoJSON del polígono de un departamento, filtrado por su código.
pub fn url_departamento(ccdd: &str) -> String {
    // Solo dos dígitos: el código va dentro de un filtro CQL.
    debug_assert!(ccdd.len() == 2 && ccdd.chars().all(|c| c.is_ascii_digit()));
    format!(
        "{INEI_DEPARTAMENTOS}?service=WFS&version=2.0.0&request=GetFeature&typeNames=Interoperabilidad:ig_departamento\
         &outputFormat=application/json&srsName=EPSG:4326&CQL_FILTER=ccdd%3D%27{ccdd}%27"
    )
}

/// Un recuadro `[oeste, sur, este, norte]` válido, en grados.
pub fn recuadro(v: &Value) -> Result<[f64; 4], String> {
    let b = v.get("bbox").unwrap_or(v);
    let n: Vec<f64> = b.as_array().map(|a| a.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
    let [o, s, e, no] = n[..] else { return Err("el recuadro no vino con sus cuatro bordes".into()) };
    if !(-180.0..=180.0).contains(&o) || !(-180.0..=180.0).contains(&e) || !(-90.0..=90.0).contains(&s) || !(-90.0..=90.0).contains(&no) {
        return Err("el recuadro está fuera del mundo".into());
    }
    if o >= e || s >= no {
        return Err("el recuadro no tiene área (o cruza el antimeridiano): dibújalo de nuevo".into());
    }
    Ok([o, s, e, no])
}

/// El recuadro como una colección GeoJSON de un polígono.
pub fn poligono_de(b: [f64; 4], nombre: &str) -> Value {
    let [o, s, e, n] = b;
    json!({"type": "FeatureCollection", "features": [{
        "type": "Feature",
        "properties": {"nombre": nombre},
        "geometry": {"type": "Polygon", "coordinates": [[[o, s], [e, s], [e, n], [o, n], [o, s]]]}
    }]})
}

/// Ancho y alto aproximados de un recuadro, en km.
pub fn medidas_km(b: [f64; 4]) -> (f64, f64) {
    let lat = ((b[1] + b[3]) / 2.0).to_radians();
    ((b[2] - b[0]) * 111.32 * lat.cos(), (b[3] - b[1]) * 110.57)
}

/// "120 × 85 km" (o en metros si es chica).
pub fn medidas_texto(b: [f64; 4]) -> String {
    let (a, h) = medidas_km(b);
    if a < 1.0 && h < 1.0 { format!("{:.0} × {:.0} m", a * 1000.0, h * 1000.0) } else { format!("{a:.0} × {h:.0} km") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn departamentos() {
        assert_eq!(departamento("cusco").unwrap(), ("08", "Cusco"));
        assert_eq!(departamento(" ANCASH ").unwrap().1, "Áncash");
        assert_eq!(departamento("8").unwrap().0, "08");
        assert_eq!(departamento("15").unwrap().1, "Lima");
        assert!(departamento("Narnia").unwrap_err().contains("Narnia"));
        assert!(url_departamento("08").ends_with("CQL_FILTER=ccdd%3D%2708%27"));
    }

    #[test]
    fn recuadros() {
        let b = recuadro(&json!({"bbox": [-72.5, -14.0, -71.5, -13.0], "crs": "EPSG:3857"})).unwrap();
        assert_eq!(b, [-72.5, -14.0, -71.5, -13.0]);
        assert!(recuadro(&json!([1, 2, 3])).is_err());
        assert!(recuadro(&json!([10, 0, 5, 1])).is_err());
        let fc = poligono_de(b, "x");
        assert_eq!(fc["features"][0]["geometry"]["coordinates"][0].as_array().unwrap().len(), 5);
        let (a, h) = medidas_km(b);
        assert!((100.0..115.0).contains(&a) && (105.0..115.0).contains(&h), "{a} {h}");
        assert_eq!(medidas_texto([0.0, 0.0, 0.001, 0.001]), "111 × 111 m");
    }
}
