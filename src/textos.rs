//! Los textos que DataPe muestra, en español. Los que llevan `{nombre}` se rellenan al mostrarlos.
//!
//! Cada uno es también la clave de su traducción (`datos/i18n/<idioma>.json`, que
//! `scripts/generar_manifiesto.py` copia a la tabla `i18n` de `plugin.json`): al cambiar un texto
//! aquí, hay que cambiar su clave allá. La prueba `idioma::tests::todo_esta_en_portugues` avisa.

pub const BIENVENIDA: &str = "¡Bienvenido a DataPe! 🇵🇪\n\
Datos públicos del Perú, desde la GeoIDEP, en tres pasos:\n\
① Elige tu zona de estudio (un departamento, un recuadro o lo que tengas seleccionado).\n\
② Abre «Temas» y toca uno: llega solo lo que cae en tu zona.\n\
③ ¿Quieres más? En «GeoIDEP» guarda los servidores WMS de una entidad.";

pub const SALUDO_BARRA: &str = "DataPe listo: empieza eligiendo tu zona de estudio en el panel";

pub const SIN_ZONA: &str = "Primero elige tu zona de estudio: en el panel DataPe, pestaña «Zona», escoge un departamento, \
dibuja un recuadro o usa los polígonos que tengas seleccionados";

pub const ZONA_VACIA: &str = "Todavía no hay zona de estudio. Elige una abajo.";

/// `{version}`.
pub const ACERCA: &str = "DataPe {version}: plugin de RustGIS que trae datos geoespaciales públicos del Perú a tu zona de estudio.\n\n\
Autor: Luis Ferrer (GitHub: lefcgis).\n\
Código: licencia MIT. Repositorio: https://github.com/lefcgis/DataPe\n\n\
De dónde vienen los datos: de los servicios WFS y WMS que las entidades públicas registran en el \
Catálogo Nacional de Servicios Web de la GeoIDEP (https://www.geoidep.gob.pe). Cada capa conserva \
en su nombre la entidad que la publica (INEI, SERNANP, MINAM, MTC, IGP, SERFOR, INGEMMET, IGN), que es \
la responsable del dato y de sus condiciones de uso.\n\n\
Reconocimiento: la forma de trabajar por zona de estudio (traer solo lo que cruza el área y recortarlo) \
se inspira en BrasilData, de Elpídio Filho (MIT, https://github.com/elpidioassinaturas/BrasilData).";

pub const AYUDA_GEOIDEP: &str = "Elige una entidad y pulsa «Guardar servidores»: sus servidores WMS quedan en el panel \
Data Sources de RustGIS, desde donde puedes ver sus capas y añadirlas al mapa.";

// --- Comandos
/// `{tema}`.
pub const NO_ES_TEMA: &str = "'{tema}' no es un tema de DataPe";
pub const ELIGE_TEMA: &str = "elige un tema en la pestaña «Temas» del panel";
/// `{tema}`.
pub const TEMA_DESCONOCIDO: &str = "tema desconocido: {tema}";
/// `{comando}`.
pub const SIN_COMANDO: &str = "DataPe no tiene el comando '{comando}'";

// --- La zona
pub const ZONA_SIN_BORDES: &str = "la capa de la zona está vacía: elígela de nuevo";
/// `{zona}`.
pub const ZONA_LISTA: &str = "Zona de estudio lista: {zona}. Ahora elige un tema";
pub const ZONA_EN_MAPA: &str = "Zona de estudio en el mapa";
pub const ELIGE_DEPARTAMENTO: &str =
    "elige el departamento en la lista de la pestaña «Zona» del panel DataPe (o pásalo como {\"departamento\": \"Cusco\"})";
/// `{texto}`.
pub const NO_ES_DEPARTAMENTO: &str = "'{texto}' no es un departamento del Perú (usa el nombre, como Cusco, o el código del INEI, como 08)";
/// `{nombre}`.
pub const ZONA_DEPARTAMENTO: &str = "Departamento de {nombre} (INEI)";
pub const PULSA_RECUADRO: &str = "pulsa «Dibujar un recuadro» en la pestaña «Zona» y arrastra un rectángulo en el mapa";
pub const RECUADRO_SIN_BORDES: &str = "el recuadro no vino con sus cuatro bordes";
pub const RECUADRO_FUERA: &str = "el recuadro está fuera del mundo";
pub const RECUADRO_SIN_AREA: &str = "el recuadro no tiene área (o cruza el antimeridiano): dibújalo de nuevo";
/// `{medidas}`.
pub const RECUADRO_GRANDE: &str = "el recuadro es muy grande ({medidas}): dibuja uno más chico, de menos de 400 000 km²";
pub const ZONA_RECUADRO: &str = "Recuadro dibujado en el mapa";
pub const SIN_CAPA_ACTIVA: &str = "no hay capa activa: haz clic en una capa de polígonos y selecciona lo que quieras estudiar";
pub const YA_ES_ZONA: &str = "esa ya es tu zona de estudio: selecciona polígonos de otra capa";
/// `{capa}`.
pub const NO_ES_POLIGONOS: &str = "«{capa}» no es una capa de polígonos";
/// `{capa}`.
pub const NADA_SELECCIONADO: &str = "no hay nada seleccionado en «{capa}»: selecciona uno o más polígonos";
pub const SIN_CAPA_SELECCION: &str = "RustGIS no devolvió la capa de la selección";
/// `{capa}`.
pub const UN_POLIGONO: &str = "1 polígono de «{capa}»";
/// `{n}`, `{capa}`.
pub const VARIOS_POLIGONOS: &str = "{n} polígonos de «{capa}»";
pub const ZONA_QUITADA: &str = "Zona de estudio quitada";

// --- Los temas
/// `{tema}`, `{entidad}`, `{error}`.
pub const TEMA_NO_RESPONDE: &str = "{tema} ({entidad}) no respondió como se esperaba: {error}";
/// `{tema}`, `{entidad}`.
pub const TEMA_SIN_DATOS: &str = "{tema}: no hay datos en tu zona ({entidad})";
/// `{tema}`.
pub const TEMA_SIN_DATOS_PANEL: &str = "{tema}: sin datos en tu zona.";
pub const SIN_RECORTE: &str = "el recorte no devolvió su capa";
/// `{tema}`, `{n}`, `{entidad}`.
pub const TEMA_FUERA: &str = "{tema}: {n} en el rectángulo, pero ninguno dentro de tu zona ({entidad})";
/// `{tema}`, `{entidad}`.
pub const TEMA_UNO: &str = "{tema}: 1 elemento en tu zona ({entidad})";
/// `{tema}`, `{n}`, `{entidad}`.
pub const TEMA_VARIOS: &str = "{tema}: {n} elementos en tu zona ({entidad})";

// --- Los servidores
pub const ELIGE_ENTIDAD: &str = "elige una entidad en la pestaña «GeoIDEP» del panel DataPe (o pásala como {\"entidad\": \"INEI\"})";
/// `{sigla}`, `{lista}`.
pub const NO_ESTA_ENTIDAD: &str = "'{sigla}' no está en la lista de GeoIDEP; elige una de: {lista}";
/// `{n}`, `{sigla}`.
pub const SERVIDORES_GUARDADOS: &str = "{n} servidores WMS de {sigla} guardados: ábrelos en el panel Data Sources";
/// `{n}`, `{total}`, `{fallas}`.
pub const SERVIDORES_FALLAS: &str = "{n} de {total} servidores guardados; fallaron: {fallas}";

/// Todos los textos de arriba: los que una traducción debe tener.
pub const TODOS: [&str; 41] = [
    BIENVENIDA,
    SALUDO_BARRA,
    SIN_ZONA,
    ZONA_VACIA,
    ACERCA,
    AYUDA_GEOIDEP,
    NO_ES_TEMA,
    ELIGE_TEMA,
    TEMA_DESCONOCIDO,
    SIN_COMANDO,
    ZONA_SIN_BORDES,
    ZONA_LISTA,
    ZONA_EN_MAPA,
    ELIGE_DEPARTAMENTO,
    NO_ES_DEPARTAMENTO,
    ZONA_DEPARTAMENTO,
    PULSA_RECUADRO,
    RECUADRO_SIN_BORDES,
    RECUADRO_FUERA,
    RECUADRO_SIN_AREA,
    RECUADRO_GRANDE,
    ZONA_RECUADRO,
    SIN_CAPA_ACTIVA,
    YA_ES_ZONA,
    NO_ES_POLIGONOS,
    NADA_SELECCIONADO,
    SIN_CAPA_SELECCION,
    UN_POLIGONO,
    VARIOS_POLIGONOS,
    ZONA_QUITADA,
    TEMA_NO_RESPONDE,
    TEMA_SIN_DATOS,
    TEMA_SIN_DATOS_PANEL,
    SIN_RECORTE,
    TEMA_FUERA,
    TEMA_UNO,
    TEMA_VARIOS,
    ELIGE_ENTIDAD,
    NO_ESTA_ENTIDAD,
    SERVIDORES_GUARDADOS,
    SERVIDORES_FALLAS,
];
