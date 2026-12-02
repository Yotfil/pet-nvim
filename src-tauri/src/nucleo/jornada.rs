//! Cuándo saltan los disparadores que dependen del reloj y de la actividad:
//! inicio de jornada, franjas del día y mucho rato sin pausa. Todo con
//! tiempos inyectados, para poder probarlo.

use super::tiempo::FechaHora;

/// Inactividad que cuenta como pausa.
pub const PAUSA_SEGUNDOS: f64 = 5.0 * 60.0;
/// Actividad continua tras la que se invita a descansar.
pub const SIN_PAUSA_SEGUNDOS: u64 = 90 * 60;
pub const HORA_MEDIODIA: u8 = 13;
pub const HORA_TARDE: u8 = 18;
/// "Hasta mañana" termina a esta hora.
pub const HORA_DESPERTAR: u64 = 6;

/// Cuenta el tiempo de actividad continua.
#[derive(Debug, Default)]
pub struct Actividad {
    activo_desde: Option<u64>,
    ultimo_paso: Option<u64>,
}

impl Actividad {
    /// Se llama periódicamente con la hora (segundos) y los segundos que lleva
    /// el equipo sin entrada. Devuelve `true` cuando se cumplen 90 minutos de
    /// actividad sin una pausa de 5; entonces el contador vuelve a empezar.
    pub fn avanzar(&mut self, ahora: u64, inactivo: f64) -> bool {
        // Si hace mucho del paso anterior, el equipo estuvo suspendido: pausa.
        let suspendido = self.ultimo_paso.is_some_and(|antes| ahora.saturating_sub(antes) as f64 >= PAUSA_SEGUNDOS);
        self.ultimo_paso = Some(ahora);
        if suspendido || !inactivo.is_finite() || inactivo >= PAUSA_SEGUNDOS {
            self.activo_desde = None;
            return false;
        }
        let desde = *self.activo_desde.get_or_insert(ahora.saturating_sub(inactivo.max(0.0) as u64));
        if ahora.saturating_sub(desde) >= SIN_PAUSA_SEGUNDOS {
            self.activo_desde = Some(ahora);
            return true;
        }
        false
    }
}

/// Disparadores de una vez al día que tocan ahora. `fecha` y `hechos` son el
/// registro persistente de lo ya avisado; se actualizan aquí. Solo saltan si
/// hay alguien delante (actividad reciente).
pub fn avisos_del_dia(
    ahora: FechaHora,
    inactivo: f64,
    fecha: &mut String,
    hechos: &mut Vec<String>,
) -> Vec<&'static str> {
    let hoy = ahora.fecha();
    if *fecha != hoy {
        *fecha = hoy;
        hechos.clear();
    }
    if !inactivo.is_finite() || inactivo >= PAUSA_SEGUNDOS {
        return Vec::new();
    }
    let mut tocan = Vec::new();
    let mut probar = |nombre: &'static str, toca: bool| {
        if toca && !hechos.iter().any(|h| h == nombre) {
            hechos.push(nombre.to_string());
            tocan.push(nombre);
        }
    };
    probar("inicio-jornada", true);
    probar("mediodia", ahora.hora == HORA_MEDIODIA);
    probar("tarde", ahora.hora == HORA_TARDE);
    tocan
}

/// Segundos que faltan para las 06:00 siguientes ("silenciar hasta mañana").
pub fn segundos_hasta_manana(ahora: FechaHora) -> u64 {
    let despertar = HORA_DESPERTAR * 3600;
    let transcurridos = ahora.segundos_del_dia();
    if transcurridos < despertar {
        despertar - transcurridos
    } else {
        24 * 3600 - transcurridos + despertar
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const MIN: u64 = 60;

    /// Simula pasos cada 30 s con el usuario activo desde `desde` hasta `hasta`.
    fn activo(contador: &mut Actividad, desde: u64, hasta: u64) -> Vec<u64> {
        (desde..=hasta).step_by(30).filter(|t| contador.avanzar(*t, 2.0)).collect()
    }

    #[test]
    fn avisa_a_los_90_minutos_de_actividad_continua() {
        let mut c = Actividad::default();
        assert_eq!(activo(&mut c, 0, 100 * MIN), [90 * MIN]);
    }

    #[test]
    fn tras_avisar_vuelve_a_contar_desde_cero() {
        let mut c = Actividad::default();
        assert_eq!(activo(&mut c, 0, 185 * MIN), [90 * MIN, 180 * MIN]);
    }

    #[test]
    fn una_pausa_de_5_minutos_reinicia_el_contador() {
        let mut c = Actividad::default();
        assert!(activo(&mut c, 0, 80 * MIN).is_empty());
        // Cinco minutos sin tocar nada.
        for t in (80 * MIN..=85 * MIN).step_by(30) {
            assert!(!c.avanzar(t, (t - 80 * MIN) as f64 + 2.0));
        }
        assert_eq!(activo(&mut c, 86 * MIN, 180 * MIN), [176 * MIN]);
    }

    #[test]
    fn una_pausa_corta_no_lo_reinicia() {
        let mut c = Actividad::default();
        assert!(activo(&mut c, 0, 80 * MIN).is_empty());
        assert!(!c.avanzar(84 * MIN, 240.0), "cuatro minutos parado no es una pausa");
        assert_eq!(activo(&mut c, 84 * MIN + 30, 100 * MIN), [90 * MIN]);
    }

    #[test]
    fn el_equipo_suspendido_cuenta_como_pausa() {
        let mut c = Actividad::default();
        assert!(activo(&mut c, 0, 80 * MIN).is_empty());
        // El siguiente paso llega dos horas después, con actividad reciente.
        assert!(!c.avanzar(200 * MIN, 1.0));
        assert_eq!(activo(&mut c, 200 * MIN + 30, 300 * MIN), [290 * MIN + 30]);
    }

    #[test]
    fn cuenta_desde_la_ultima_entrada_no_desde_el_primer_paso() {
        let mut c = Actividad::default();
        // En el primer paso ya llevaba 100 s trabajando: cuenta desde el 900.
        assert!(!c.avanzar(1000, 100.0));
        let avisos = activo(&mut c, 1030, 1000 + SIN_PAUSA_SEGUNDOS);
        assert_eq!(avisos, [900 + SIN_PAUSA_SEGUNDOS + 10]);
    }

    fn a_las(hora: u8, minuto: u8) -> FechaHora {
        FechaHora { anio: 2026, mes: 11, dia: 14, hora, minuto, segundo: 0 }
    }

    #[test]
    fn inicio_de_jornada_una_vez_al_dia() {
        let (mut fecha, mut hechos) = (String::new(), Vec::new());
        assert_eq!(avisos_del_dia(a_las(9, 0), 1.0, &mut fecha, &mut hechos), ["inicio-jornada"]);
        assert!(avisos_del_dia(a_las(9, 1), 1.0, &mut fecha, &mut hechos).is_empty());
        assert_eq!(fecha, "2026-11-14");
        let manana = FechaHora { dia: 15, ..a_las(8, 30) };
        assert_eq!(avisos_del_dia(manana, 1.0, &mut fecha, &mut hechos), ["inicio-jornada"]);
        assert_eq!(hechos, ["inicio-jornada"]);
    }

    #[test]
    fn franjas_a_las_13_y_a_las_18_una_vez_al_dia() {
        let (mut fecha, mut hechos) = ("2026-11-14".to_string(), vec!["inicio-jornada".to_string()]);
        assert!(avisos_del_dia(a_las(12, 59), 1.0, &mut fecha, &mut hechos).is_empty());
        assert_eq!(avisos_del_dia(a_las(13, 0), 1.0, &mut fecha, &mut hechos), ["mediodia"]);
        assert!(avisos_del_dia(a_las(13, 30), 1.0, &mut fecha, &mut hechos).is_empty());
        assert!(avisos_del_dia(a_las(14, 0), 1.0, &mut fecha, &mut hechos).is_empty());
        assert_eq!(avisos_del_dia(a_las(18, 20), 1.0, &mut fecha, &mut hechos), ["tarde"]);
        assert!(avisos_del_dia(a_las(18, 21), 1.0, &mut fecha, &mut hechos).is_empty());
    }

    #[test]
    fn sin_nadie_delante_no_salta_y_queda_pendiente() {
        let (mut fecha, mut hechos) = ("2026-11-14".to_string(), vec!["inicio-jornada".to_string()]);
        assert!(avisos_del_dia(a_las(13, 0), 900.0, &mut fecha, &mut hechos).is_empty());
        assert_eq!(avisos_del_dia(a_las(13, 40), 3.0, &mut fecha, &mut hechos), ["mediodia"]);
    }

    #[test]
    fn lo_ya_avisado_se_recuerda_entre_arranques() {
        // Mismos valores que se habrían leído de estado.json.
        let (mut fecha, mut hechos) = ("2026-11-14".to_string(), vec!["inicio-jornada".to_string(), "mediodia".to_string()]);
        assert!(avisos_del_dia(a_las(13, 10), 1.0, &mut fecha, &mut hechos).is_empty());
    }

    #[test]
    fn hasta_manana_son_las_seis() {
        assert_eq!(segundos_hasta_manana(a_las(16, 0)), 14 * 3600);
        assert_eq!(segundos_hasta_manana(a_las(23, 59)), 6 * 3600 + 60);
        assert_eq!(segundos_hasta_manana(a_las(6, 0)), 24 * 3600);
        assert_eq!(segundos_hasta_manana(a_las(1, 0)), 5 * 3600, "de madrugada, las seis de ese mismo día");
    }
}
