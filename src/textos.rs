//! Los textos que DataPe muestra.

pub const BIENVENIDA: &str = "¡Bienvenido a DataPe! 🇵🇪\n\
Datos públicos del Perú, desde la GeoIDEP, en tres pasos:\n\
① Elige tu zona de estudio (un departamento, un recuadro o lo que tengas seleccionado).\n\
② Abre «Temas» y toca uno: llega solo lo que cae en tu zona.\n\
③ ¿Quieres más? En «GeoIDEP» guarda los servidores WMS de una entidad.";

pub const SALUDO_BARRA: &str = "DataPe listo: empieza eligiendo tu zona de estudio en el panel";

pub const SIN_ZONA: &str = "Primero elige tu zona de estudio: en el panel DataPe, pestaña «Zona», escoge un departamento, \
dibuja un recuadro o usa los polígonos que tengas seleccionados";

pub const ZONA_VACIA: &str = "Todavía no hay zona de estudio. Elige una abajo.";

pub const ACERCA: &str = concat!(
    "DataPe ",
    env!("CARGO_PKG_VERSION"),
    ": plugin de RustGIS que trae datos geoespaciales públicos del Perú a tu zona de estudio.\n\n",
    "Autor: Luis Ferrer (GitHub: lefcgis).\n",
    "Código: licencia MIT. Repositorio: https://github.com/lefcgis/DataPe\n\n",
    "De dónde vienen los datos: de los servicios WFS y WMS que las entidades públicas registran en el ",
    "Catálogo Nacional de Servicios Web de la GeoIDEP (https://www.geoidep.gob.pe). Cada capa conserva ",
    "en su nombre la entidad que la publica (INEI, SERNANP, MINAM, MTC, IGP, SERFOR, INGEMMET, IGN), que es ",
    "la responsable del dato y de sus condiciones de uso.\n\n",
    "Reconocimiento: la forma de trabajar por zona de estudio (traer solo lo que cruza el área y recortarlo) ",
    "se inspira en BrasilData, de Elpídio Filho (MIT, https://github.com/elpidioassinaturas/BrasilData)."
);

/// La pestaña de ayuda de cada sección del panel.
pub const AYUDA_TEMAS: &str = "Toca un tema: DataPe lo pide al servicio de la entidad solo para el rectángulo de tu zona \
y lo recorta con su contorno exacto. La caja de búsqueda filtra por nombre.";

pub const AYUDA_GEOIDEP: &str = "Elige una entidad y pulsa «Guardar servidores»: sus servidores WMS quedan en el panel \
Data Sources de RustGIS, desde donde puedes ver sus capas y añadirlas al mapa.";
