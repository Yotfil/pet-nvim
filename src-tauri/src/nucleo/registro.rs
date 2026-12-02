//! Registro de búsquedas sin resultado: qué se escribe en cada línea.

use super::tiempo::FechaHora;

/// Longitud máxima, en caracteres, de la consulta que se anota.
pub const MAX_CONSULTA: usize = 200;

/// Deja la consulta en una sola línea de texto corriente: sin saltos de línea
/// ni caracteres de control, sin espacios repetidos y con un máximo de
/// [`MAX_CONSULTA`] caracteres. `None` si no queda nada que anotar.
pub fn sanear_consulta(consulta: &str) -> Option<String> {
    let limpia: String = consulta
        .chars()
        // No hace falta mirar más allá: lo que sobre se descarta igualmente.
        .take(MAX_CONSULTA * 4)
        .map(|c| if c.is_control() || c.is_whitespace() { ' ' } else { c })
        .collect();
    let en_una_linea = limpia.split(' ').filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    let recortada: String = en_una_linea.chars().take(MAX_CONSULTA).collect();
    let recortada = recortada.trim_end().to_string();
    (!recortada.is_empty()).then_some(recortada)
}

/// La línea que se añade al registro: fecha, tabulador y consulta.
pub fn linea_sin_resultado(ahora: FechaHora, consulta: &str) -> Option<String> {
    sanear_consulta(consulta).map(|c| format!("{}\t{c}", ahora.fecha_y_hora()))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const AHORA: FechaHora = FechaHora { anio: 2026, mes: 11, dia: 14, hora: 9, minuto: 5, segundo: 0 };

    #[test]
    fn formato_de_la_linea() {
        assert_eq!(
            linea_sin_resultado(AHORA, "plegar código").unwrap(),
            "2026-11-14 09:05\tplegar código"
        );
    }

    #[test]
    fn una_sola_linea_sin_caracteres_de_control() {
        let linea = linea_sin_resultado(AHORA, "  uno\r\n2026-01-01 00:00\tfalsa\u{0}\u{1b}[31m  dos\u{2028}tres ").unwrap();
        assert_eq!(linea, "2026-11-14 09:05\tuno 2026-01-01 00:00 falsa [31m dos tres");
        assert_eq!(linea.matches('\t').count(), 1);
        assert!(!linea.contains(['\n', '\r']));
    }

    #[test]
    fn maximo_200_caracteres() {
        let larga = "ñ".repeat(5000);
        assert_eq!(sanear_consulta(&larga).unwrap().chars().count(), MAX_CONSULTA);
    }

    #[test]
    fn nada_que_anotar() {
        assert!(linea_sin_resultado(AHORA, "").is_none());
        assert!(linea_sin_resultado(AHORA, " \n\t ").is_none());
    }
}
