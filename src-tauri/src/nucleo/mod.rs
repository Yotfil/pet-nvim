//! Núcleo: reglas puras (diccionario, verificación, geometría, estado). No
//! importa Tauri, no lee archivos ni el reloj: todo le llega por parámetros.

pub mod diccionario;
pub mod estado;
pub mod frases;
pub mod geometria;
pub mod jornada;
pub mod registro;
pub mod tiempo;
pub mod verificador;
