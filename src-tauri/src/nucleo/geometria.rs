//! Dónde va la ventana. La mascota ocupa siempre el mismo sitio de la pantalla
//! y la ventana crece desde ella (para la caja o el bocadillo) hacia donde
//! haya hueco. Todo en píxeles lógicos, con el origen arriba a la izquierda.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub ancho: f64,
    pub alto: f64,
}

impl Rect {
    fn derecha(&self) -> f64 {
        self.x + self.ancho
    }
    fn abajo(&self) -> f64 {
        self.y + self.alto
    }
    fn contiene(&self, otro: &Rect) -> bool {
        otro.x >= self.x && otro.y >= self.y && otro.derecha() <= self.derecha() && otro.abajo() <= self.abajo()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Horizontal {
    Derecha,
    Izquierda,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Vertical {
    Abajo,
    Arriba,
}

/// En qué esquina de la ventana queda la mascota.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Anclaje {
    pub horizontal: Horizontal,
    pub vertical: Vertical,
}

pub const TAMANO_MASCOTA_MIN: f64 = 16.0;
pub const TAMANO_MASCOTA_MAX: f64 = 512.0;
pub const ANCHO_MAX: f64 = 800.0;
pub const ALTO_MAX: f64 = 900.0;
/// Separación del borde de la pantalla en la posición inicial.
pub const MARGEN_INICIAL: f64 = 24.0;

fn acotar(valor: f64, minimo: f64, maximo: f64) -> f64 {
    if valor.is_finite() {
        valor.clamp(minimo, maximo.max(minimo))
    } else {
        minimo
    }
}

/// Acota lo que pide la interfaz: tamaño de la mascota y del contenido total.
/// Devuelve `(mascota_ancho, mascota_alto, ancho, alto)`.
pub fn acotar_tamanos(mascota: (f64, f64), contenido: (f64, f64), area: Rect) -> (f64, f64, f64, f64) {
    let mascota_ancho = acotar(mascota.0, TAMANO_MASCOTA_MIN, TAMANO_MASCOTA_MAX.min(area.ancho));
    let mascota_alto = acotar(mascota.1, TAMANO_MASCOTA_MIN, TAMANO_MASCOTA_MAX.min(area.alto));
    let ancho = acotar(contenido.0, mascota_ancho, ANCHO_MAX.min(area.ancho));
    let alto = acotar(contenido.1, mascota_alto, ALTO_MAX.min(area.alto));
    (mascota_ancho, mascota_alto, ancho, alto)
}

/// Esquina inferior derecha del área útil.
pub fn mascota_inicial(area: Rect, ancho: f64, alto: f64) -> Rect {
    Rect {
        x: area.derecha() - ancho - MARGEN_INICIAL,
        y: area.abajo() - alto - MARGEN_INICIAL,
        ancho,
        alto,
    }
}

/// ¿Está la mascota entera dentro de alguna pantalla?
pub fn mascota_visible(mascota: Rect, areas: &[Rect]) -> bool {
    mascota.x.is_finite() && mascota.y.is_finite() && areas.iter().any(|area| area.contiene(&mascota))
}

/// Marco de la ventana para un contenido de `ancho` × `alto` sin mover la
/// mascota: crece hacia arriba y hacia la izquierda si cabe; si no, hacia
/// abajo o hacia la derecha.
pub fn marco_ventana(mascota: Rect, ancho: f64, alto: f64, area: Rect) -> (Rect, Anclaje) {
    let x_si_derecha = mascota.derecha() - ancho;
    let horizontal = if x_si_derecha >= area.x || mascota.x + ancho > area.derecha() {
        Horizontal::Derecha
    } else {
        Horizontal::Izquierda
    };
    let y_si_abajo = mascota.abajo() - alto;
    let vertical = if y_si_abajo >= area.y || mascota.y + alto > area.abajo() {
        Vertical::Abajo
    } else {
        Vertical::Arriba
    };
    let marco = Rect {
        x: match horizontal {
            Horizontal::Derecha => x_si_derecha,
            Horizontal::Izquierda => mascota.x,
        },
        y: match vertical {
            Vertical::Abajo => y_si_abajo,
            Vertical::Arriba => mascota.y,
        },
        ancho,
        alto,
    };
    (marco, Anclaje { horizontal, vertical })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const PANTALLA: Rect = Rect { x: 0.0, y: 25.0, ancho: 1440.0, alto: 875.0 };

    fn mascota(x: f64, y: f64) -> Rect {
        Rect { x, y, ancho: 100.0, alto: 100.0 }
    }

    #[test]
    fn en_reposo_la_ventana_es_la_mascota() {
        let m = mascota(1300.0, 780.0);
        let (marco, _) = marco_ventana(m, 100.0, 100.0, PANTALLA);
        assert_eq!(marco, m);
    }

    #[test]
    fn crece_hacia_arriba_y_a_la_izquierda_sin_mover_la_mascota() {
        let m = mascota(1300.0, 780.0);
        let (marco, anclaje) = marco_ventana(m, 380.0, 420.0, PANTALLA);
        assert_eq!(anclaje, Anclaje { horizontal: Horizontal::Derecha, vertical: Vertical::Abajo });
        assert_eq!((marco.derecha(), marco.abajo()), (m.derecha(), m.abajo()));
        assert_eq!((marco.x, marco.y), (1020.0, 460.0));
    }

    #[test]
    fn junto_al_borde_izquierdo_crece_a_la_derecha() {
        let m = mascota(10.0, 780.0);
        let (marco, anclaje) = marco_ventana(m, 380.0, 420.0, PANTALLA);
        assert_eq!(anclaje.horizontal, Horizontal::Izquierda);
        assert_eq!(marco.x, m.x);
    }

    #[test]
    fn junto_al_borde_superior_crece_hacia_abajo() {
        let m = mascota(1300.0, 30.0);
        let (marco, anclaje) = marco_ventana(m, 380.0, 420.0, PANTALLA);
        assert_eq!(anclaje.vertical, Vertical::Arriba);
        assert_eq!(marco.y, m.y);
    }

    #[test]
    fn posicion_inicial_abajo_a_la_derecha_y_visible() {
        let m = mascota_inicial(PANTALLA, 100.0, 100.0);
        assert_eq!((m.x, m.y), (1316.0, 776.0));
        assert!(mascota_visible(m, &[PANTALLA]));
    }

    #[test]
    fn detecta_una_posicion_fuera_de_las_pantallas() {
        assert!(!mascota_visible(mascota(5000.0, 100.0), &[PANTALLA]));
        assert!(!mascota_visible(mascota(1400.0, 100.0), &[PANTALLA]), "a medias fuera");
        assert!(!mascota_visible(mascota(f64::NAN, 100.0), &[PANTALLA]));
        let segunda = Rect { x: 1440.0, y: 0.0, ancho: 1920.0, alto: 1080.0 };
        assert!(mascota_visible(mascota(2000.0, 100.0), &[PANTALLA, segunda]));
    }

    #[test]
    fn acota_lo_que_pide_la_interfaz() {
        let (ma, mh, a, h) = acotar_tamanos((96.0, 96.0), (360.0, 400.0), PANTALLA);
        assert_eq!((ma, mh, a, h), (96.0, 96.0, 360.0, 400.0));
        let (ma, mh, a, h) = acotar_tamanos((f64::NAN, -5.0), (1e9, f64::INFINITY), PANTALLA);
        assert_eq!((ma, mh), (TAMANO_MASCOTA_MIN, TAMANO_MASCOTA_MIN));
        assert_eq!((a, h), (ANCHO_MAX, TAMANO_MASCOTA_MIN));
        let (_, _, a, h) = acotar_tamanos((96.0, 96.0), (10.0, 10.0), PANTALLA);
        assert_eq!((a, h), (96.0, 96.0), "nunca menor que la mascota");
    }
}
