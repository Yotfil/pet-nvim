//! Estado que la app guarda entre arranques (`estado.json`). Lo que se lee del
//! archivo se trata como entrada externa: cada valor se valida por separado y,
//! si no sirve, se usa el de por defecto.

use serde_json::{json, Value};

pub const ATAJO_POR_DEFECTO: &str = "Ctrl+Shift+Space";

/// Límite razonable para una coordenada de pantalla, en píxeles lógicos.
const COORDENADA_MAX: f64 = 100_000.0;
/// Silencio máximo admitido al leer el archivo: algo más de un día.
pub const SILENCIO_MAX_SEGUNDOS: u64 = 26 * 3600;

#[derive(Clone, Debug, PartialEq)]
pub struct EstadoGuardado {
    /// Atajo global, con la notación `Ctrl+Shift+Space`.
    pub atajo: String,
    /// Esquina superior izquierda de la mascota, en píxeles lógicos.
    pub posicion: Option<(f64, f64)>,
    /// Instante (segundos desde 1970) hasta el que la mascota no habla.
    pub silencio_hasta: Option<u64>,
    /// Día (`AAAA-MM-DD`) al que corresponden `avisos_hechos`.
    pub avisos_fecha: String,
    /// Disparadores de una vez al día que ya saltaron ese día.
    pub avisos_hechos: Vec<String>,
}

impl Default for EstadoGuardado {
    fn default() -> Self {
        Self {
            atajo: ATAJO_POR_DEFECTO.to_string(),
            posicion: None,
            silencio_hasta: None,
            avisos_fecha: String::new(),
            avisos_hechos: Vec::new(),
        }
    }
}

fn es_fecha(texto: &str) -> bool {
    let b = texto.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

/// Interpreta `estado.json`. `atajo_valido` decide si un texto es un atajo
/// reconocible (lo aporta quien registra el atajo). `ahora` son los segundos
/// desde 1970. Nunca falla: lo que no valida se sustituye por su valor por
/// defecto.
pub fn interpretar(texto: &str, ahora: u64, atajo_valido: impl Fn(&str) -> bool) -> EstadoGuardado {
    let mut estado = EstadoGuardado::default();
    let Ok(Value::Object(raiz)) = serde_json::from_str::<Value>(texto) else {
        return estado;
    };

    if let Some(atajo) = raiz.get("atajo").and_then(Value::as_str) {
        if atajo.len() <= 64 && atajo_valido(atajo) {
            estado.atajo = atajo.to_string();
        }
    }

    if let Some(posicion) = raiz.get("posicion") {
        let coordenada = |nombre: &str| {
            posicion
                .get(nombre)
                .and_then(Value::as_f64)
                .filter(|v| v.is_finite() && v.abs() <= COORDENADA_MAX)
        };
        if let (Some(x), Some(y)) = (coordenada("x"), coordenada("y")) {
            estado.posicion = Some((x, y));
        }
    }

    if let Some(hasta) = raiz.get("silencio_hasta").and_then(Value::as_u64) {
        if hasta > ahora && hasta - ahora <= SILENCIO_MAX_SEGUNDOS {
            estado.silencio_hasta = Some(hasta);
        }
    }

    if let Some(fecha) = raiz.get("avisos_fecha").and_then(Value::as_str).filter(|f| es_fecha(f)) {
        estado.avisos_fecha = fecha.to_string();
        if let Some(hechos) = raiz.get("avisos_hechos").and_then(Value::as_array) {
            estado.avisos_hechos = hechos
                .iter()
                .filter_map(Value::as_str)
                .filter(|h| h.len() <= 32 && h.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
                .take(16)
                .map(str::to_string)
                .collect();
        }
    }

    estado
}

pub fn serializar(estado: &EstadoGuardado) -> String {
    let valor = json!({
        "atajo": estado.atajo,
        "posicion": estado.posicion.map(|(x, y)| json!({ "x": x, "y": y })),
        "silencio_hasta": estado.silencio_hasta,
        "avisos_fecha": estado.avisos_fecha,
        "avisos_hechos": estado.avisos_hechos,
    });
    let mut texto = serde_json::to_string_pretty(&valor).unwrap_or_else(|_| "{}".into());
    texto.push('\n');
    texto
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const AHORA: u64 = 1_800_000_000;

    fn leer(texto: &str) -> EstadoGuardado {
        interpretar(texto, AHORA, |atajo| atajo.contains('+'))
    }

    #[test]
    fn ida_y_vuelta() {
        let estado = EstadoGuardado {
            atajo: "Alt+Space".into(),
            posicion: Some((120.5, 640.0)),
            silencio_hasta: Some(AHORA + 3600),
            avisos_fecha: "2026-11-14".into(),
            avisos_hechos: vec!["inicio-jornada".into(), "mediodia".into()],
        };
        assert_eq!(leer(&serializar(&estado)), estado);
    }

    #[test]
    fn un_archivo_corrupto_da_los_valores_por_defecto() {
        for texto in ["", "{", "null", "[1,2]", "\"hola\"", "{\"atajo\": 7, \"posicion\": \"aquí\"}"] {
            assert_eq!(leer(texto), EstadoGuardado::default(), "{texto}");
        }
    }

    #[test]
    fn cada_valor_se_valida_por_separado() {
        let estado = leer(
            r#"{"atajo": "no es un atajo", "posicion": {"x": 10, "y": 20},
                "silencio_hasta": "mañana", "avisos_fecha": "ayer", "avisos_hechos": ["x"]}"#,
        );
        assert_eq!(estado.atajo, ATAJO_POR_DEFECTO);
        assert_eq!(estado.posicion, Some((10.0, 20.0)));
        assert_eq!(estado.silencio_hasta, None);
        assert!(estado.avisos_fecha.is_empty() && estado.avisos_hechos.is_empty());
    }

    #[test]
    fn posiciones_imposibles_se_descartan() {
        assert_eq!(leer(r#"{"posicion": {"x": 1e300, "y": 5}}"#).posicion, None);
        assert_eq!(leer(r#"{"posicion": {"x": 5}}"#).posicion, None);
        assert_eq!(leer(r#"{"posicion": [1, 2]}"#).posicion, None);
    }

    #[test]
    fn un_silencio_pasado_o_desmesurado_no_cuenta() {
        assert_eq!(leer(&format!(r#"{{"silencio_hasta": {}}}"#, AHORA - 1)).silencio_hasta, None);
        assert_eq!(leer(&format!(r#"{{"silencio_hasta": {}}}"#, AHORA + 10 * 365 * 86400)).silencio_hasta, None);
        assert_eq!(leer(&format!(r#"{{"silencio_hasta": {}}}"#, AHORA + 60)).silencio_hasta, Some(AHORA + 60));
    }

    #[test]
    fn los_avisos_solo_admiten_identificadores_simples() {
        let estado = leer(r#"{"avisos_fecha": "2026-11-14", "avisos_hechos": ["mediodia", "<script>", 7, "tarde"]}"#);
        assert_eq!(estado.avisos_hechos, ["mediodia", "tarde"]);
    }
}
