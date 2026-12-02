//! La ventana: se crea con la navegación cerrada y se ajusta a lo visible sin
//! mover la mascota de su sitio en la pantalla.

use std::sync::atomic::Ordering;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Monitor, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use crate::nucleo::geometria::{self, Anclaje, Rect};
use crate::{seguridad, Estado, VENTANA};

/// Tras un ajuste hecho por la app, los avisos de "ventana movida" se ignoran
/// este tiempo: son suyos, no un arrastre del usuario.
const PAUSA_TRAS_AJUSTE: Duration = Duration::from_millis(600);

struct Interno {
    /// Dónde está la mascota en la pantalla (píxeles lógicos).
    mascota: Option<Rect>,
    /// La ventana mide ahora mismo lo que la mascota: no hay caja ni bocadillo.
    en_reposo: bool,
    ultimo_ajuste: Option<Instant>,
    /// Ya hay un hilo esperando a que el arrastre se detenga para guardar.
    guardado_pendiente: bool,
}

pub struct EstadoVentana(Mutex<Interno>);

impl EstadoVentana {
    /// `posicion`: la guardada en `estado.json`, ya validada como número.
    pub fn nuevo(posicion: Option<(f64, f64)>) -> Self {
        Self(Mutex::new(Interno {
            mascota: posicion.map(|(x, y)| Rect { x, y, ancho: 0.0, alto: 0.0 }),
            en_reposo: false,
            ultimo_ajuste: None,
            guardado_pendiente: false,
        }))
    }
}

/// Crea la ventana desde la configuración, cerrando la navegación: la
/// interfaz no puede salir de su propio origen ni abrir otras ventanas.
pub fn crear(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|v| v.label == VENTANA)
        .ok_or("falta la ventana principal en tauri.conf.json")?
        .clone();
    let servidor_dev = if tauri::is_dev() { app.config().build.dev_url.clone() } else { None };
    let ventana = WebviewWindowBuilder::from_config(app, &config)?
        .on_navigation(move |destino| seguridad::navegacion_permitida(destino, servidor_dev.as_ref()))
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .build()?;

    let manejador = app.clone();
    ventana.on_window_event(move |evento| {
        if let WindowEvent::Moved(_) = evento {
            al_mover(&manejador);
        }
    });
    Ok(())
}

fn area_logica(monitor: &Monitor) -> Rect {
    let escala = monitor.scale_factor();
    let area = monitor.work_area();
    Rect {
        x: f64::from(area.position.x) / escala,
        y: f64::from(area.position.y) / escala,
        ancho: f64::from(area.size.width) / escala,
        alto: f64::from(area.size.height) / escala,
    }
}

fn areas(ventana: &WebviewWindow) -> Vec<Rect> {
    ventana.available_monitors().unwrap_or_default().iter().map(area_logica).collect()
}

/// Área útil de la pantalla donde está (o debe estar) la mascota.
fn area_para(ventana: &WebviewWindow, mascota: Option<Rect>) -> Option<Rect> {
    let todas = areas(ventana);
    mascota
        .and_then(|m| todas.iter().copied().find(|a| geometria::mascota_visible(m, &[*a])))
        .or_else(|| ventana.primary_monitor().ok().flatten().as_ref().map(area_logica))
        .or_else(|| todas.first().copied())
}

/// Ajusta la ventana a un contenido de `contenido` (ancho, alto) con la
/// mascota de tamaño `mascota`, y dice en qué esquina queda la mascota.
pub fn ajustar(app: &AppHandle, mascota: (f64, f64), contenido: (f64, f64)) -> Result<Anclaje, String> {
    let ventana = app.get_webview_window(VENTANA).ok_or("no existe la ventana principal")?;
    let estado = app.state::<Estado>();
    let mut interno = estado.ventana.0.lock().unwrap();

    let guardada = interno.mascota;
    let area = area_para(&ventana, guardada.filter(|m| m.ancho > 0.0)).ok_or("no hay ninguna pantalla")?;
    let (mascota_ancho, mascota_alto, ancho, alto) = geometria::acotar_tamanos(mascota, contenido, area);

    // La posición guardada vale si la mascota cabe entera en alguna pantalla;
    // si no (otra resolución, pantalla desconectada), vuelve a la esquina.
    let figura = guardada
        .map(|m| Rect { ancho: mascota_ancho, alto: mascota_alto, ..m })
        .filter(|m| geometria::mascota_visible(*m, &areas(&ventana)))
        .unwrap_or_else(|| geometria::mascota_inicial(area, mascota_ancho, mascota_alto));
    let area = area_para(&ventana, Some(figura)).unwrap_or(area);
    let (marco, anclaje) = geometria::marco_ventana(figura, ancho, alto, area);

    interno.mascota = Some(figura);
    interno.en_reposo = ancho <= mascota_ancho && alto <= mascota_alto;
    interno.ultimo_ajuste = Some(Instant::now());
    drop(interno);

    ventana.set_size(LogicalSize::new(marco.ancho, marco.alto)).map_err(|e| e.to_string())?;
    ventana.set_position(LogicalPosition::new(marco.x, marco.y)).map_err(|e| e.to_string())?;
    Ok(anclaje)
}

/// La ventana se movió. Si fue el usuario arrastrando la mascota en reposo,
/// esa es su nueva posición y se guarda.
fn al_mover(app: &AppHandle) {
    let Some(ventana) = app.get_webview_window(VENTANA) else {
        return;
    };
    let estado = app.state::<Estado>();
    if estado.caja_abierta.load(Ordering::SeqCst) {
        return;
    }
    let nueva = {
        let mut interno = estado.ventana.0.lock().unwrap();
        let reciente = interno.ultimo_ajuste.is_some_and(|t| t.elapsed() < PAUSA_TRAS_AJUSTE);
        let Some(mascota) = interno.mascota else {
            return;
        };
        if !interno.en_reposo || reciente {
            return;
        }
        let (Ok(posicion), Ok(escala)) = (ventana.outer_position(), ventana.scale_factor()) else {
            return;
        };
        let movida = Rect {
            x: f64::from(posicion.x) / escala,
            y: f64::from(posicion.y) / escala,
            ..mascota
        };
        if (movida.x - mascota.x).abs() < 0.5 && (movida.y - mascota.y).abs() < 0.5 {
            return;
        }
        interno.mascota = Some(movida);
        // Un arrastre da muchos avisos seguidos: basta un hilo esperando.
        if std::mem::replace(&mut interno.guardado_pendiente, true) {
            return;
        }
        movida
    };
    programar_guardado(app, nueva);
}

/// Guarda la posición cuando el arrastre se detiene, no en cada píxel: un solo
/// hilo espera hasta que la mascota lleva `ESPERA_GUARDADO` sin moverse.
fn programar_guardado(app: &AppHandle, posicion: Rect) {
    const ESPERA_GUARDADO: Duration = Duration::from_millis(700);
    let app = app.clone();
    std::thread::spawn(move || {
        let estado = app.state::<Estado>();
        let mut vista = Some(posicion);
        let quieta = loop {
            std::thread::sleep(ESPERA_GUARDADO);
            let mut interno = estado.ventana.0.lock().unwrap();
            if interno.mascota == vista {
                interno.guardado_pendiente = false;
                break vista;
            }
            vista = interno.mascota;
        };
        if let Some(mascota) = quieta {
            estado.guardar(|guardado| guardado.posicion = Some((mascota.x, mascota.y)));
        }
    });
}

/// Tamaño actual de la ventana en píxeles lógicos (para la autoprueba).
#[cfg(debug_assertions)]
pub fn tamano_logico(app: &AppHandle) -> Option<(f64, f64)> {
    let ventana = app.get_webview_window(VENTANA)?;
    let escala = ventana.scale_factor().ok()?;
    let fisico = ventana.inner_size().ok()?;
    Some((f64::from(fisico.width) / escala, f64::from(fisico.height) / escala))
}

/// Posición actual de la ventana en píxeles lógicos (para la autoprueba).
#[cfg(debug_assertions)]
pub fn posicion_logica(app: &AppHandle) -> Option<(f64, f64)> {
    let ventana = app.get_webview_window(VENTANA)?;
    let escala = ventana.scale_factor().ok()?;
    let fisica = ventana.outer_position().ok()?;
    Some((f64::from(fisica.x) / escala, f64::from(fisica.y) / escala))
}
