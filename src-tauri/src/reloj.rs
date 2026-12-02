//! Paso periódico de la app: cada 30 segundos mira la hora y cuánto lleva el
//! equipo sin entrada, y emite los disparadores de frases que toquen. También
//! da por terminado el silencio cuando vence.

use std::thread::sleep;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};

use crate::nucleo::jornada::{avisos_del_dia, Actividad};
use crate::{emitir_estado, menu, segundos_desde_1970, Estado};

const PRIMER_PASO: Duration = Duration::from_secs(8);
const PERIODO: Duration = Duration::from_secs(30);

fn paso(app: &AppHandle, actividad: &mut Actividad) {
    let estado = app.state::<Estado>();
    let ahora = segundos_desde_1970();

    // El silencio venció: la mascota despierta y el menú deja de ofrecer "Reactivar".
    let vencido = estado.guardado.lock().unwrap().silencio_hasta.is_some_and(|hasta| hasta <= ahora);
    if vencido {
        estado.guardar(|guardado| guardado.silencio_hasta = None);
        menu::actualizar(app);
        emitir_estado(app);
    }

    let inactivo = estado.plataforma.segundos_inactivo();
    let mut disparadores: Vec<&'static str> = Vec::new();

    let (mut fecha, mut hechos) = {
        let guardado = estado.guardado.lock().unwrap();
        (guardado.avisos_fecha.clone(), guardado.avisos_hechos.clone())
    };
    let del_dia = avisos_del_dia(estado.plataforma.ahora_local(), inactivo, &mut fecha, &mut hechos);
    if !del_dia.is_empty() {
        estado.guardar(|guardado| {
            guardado.avisos_fecha = fecha;
            guardado.avisos_hechos = hechos;
        });
        disparadores.extend(del_dia);
    }
    if actividad.avanzar(ahora, inactivo) {
        disparadores.push("sin-pausa");
    }

    // La interfaz decide si habla (espaciado de 20 minutos, silencio).
    for disparador in disparadores {
        let _ = app.emit("disparador", disparador);
    }
}

pub fn lanzar(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let mut actividad = Actividad::default();
        sleep(PRIMER_PASO);
        loop {
            paso(&app, &mut actividad);
            sleep(PERIODO);
        }
    });
}
