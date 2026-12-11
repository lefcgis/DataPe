//! DataPe: datos geoespaciales públicos del Perú (GeoIDEP) para una zona de estudio en RustGIS.
//!
//! Cómo trabaja:
//! - La **zona de estudio** es una capa de polígonos con nombre fijo ([`ZONA`]): un plugin no
//!   guarda nada entre llamadas, así que la zona vive en el mapa. Sale de un departamento (WFS del
//!   INEI filtrado por su código), de un recuadro dibujado en el mapa o de la selección.
//! - Un **tema** ([`catalogo`]) llega por `service.add` solo para el rectángulo de la zona y luego
//!   `gp.run clip` lo recorta por el contorno exacto.
//! - Los **servidores** WMS de una entidad ([`servidores`]) se guardan en las fuentes de datos de
//!   RustGIS (`sources.save`).
//!
//! Lo que habla con RustGIS ([`comandos`]) solo compila para wasm; el resto se prueba con
//! `cargo test`.

pub mod catalogo;
pub mod idioma;
pub mod panel;
pub mod servidores;
pub mod textos;
pub mod zona;

#[cfg(target_arch = "wasm32")]
mod comandos;

/// El comienzo del nombre de toda capa de DataPe.
pub const PREFIJO: &str = "DataPe · ";

/// La capa de la zona de estudio.
pub const ZONA: &str = "DataPe · Zona de estudio";

/// El color de la zona: el rojo de la bandera.
pub const ROJO: &str = "#D91023";
