//! macOS: la ventana se convierte en un `NSPanel` no activador. Un panel así
//! puede recibir teclado sin que la app pase a ser la activa, de modo que la
//! terminal sigue siendo la app activa mientras se escribe en la caja.
//!
//! El uso de `tauri-nspanel` queda aislado en este archivo.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{ActivationPolicy, AppHandle, Manager, Wry};
use tauri_nspanel::objc2::msg_send;
use tauri_nspanel::objc2::runtime::AnyObject;
use tauri_nspanel::objc2_app_kit::{NSApplication, NSWindowStyleMask, NSWorkspace};
use tauri_nspanel::objc2_foundation::MainThreadMarker;
use tauri_nspanel::{CollectionBehavior, ManagerExt, PanelLevel, WebviewWindowExt};

use super::Plataforma;
use crate::nucleo::tiempo::FechaHora;

const VENTANA: &str = "principal";

/// Solo con la caja abierta el panel acepta ser la ventana con teclado. En
/// reposo no puede serlo, y por eso un clic sobre la mascota no quita el foco.
static ACEPTA_TECLADO: AtomicBool = AtomicBool::new(false);

// En su propio módulo: el macro trae sus propias importaciones.
mod panel {
    use super::ACEPTA_TECLADO;
    use std::sync::atomic::Ordering;
    use tauri_nspanel::tauri_panel;

    tauri_panel! {
        panel!(PanelMascota {
            config: {
                can_become_key_window: ACEPTA_TECLADO.load(Ordering::Relaxed),
                can_become_main_window: false,
                is_floating_panel: true
            }
        })
    }
}
use panel::PanelMascota;

pub fn registrar(constructor: tauri::Builder<Wry>) -> tauri::Builder<Wry> {
    constructor.plugin(tauri_nspanel::init())
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSourceSecondsSinceLastEventType(estado: i32, tipo: u32) -> f64;
}

pub struct MacOs;

impl Plataforma for MacOs {
    fn preparar_ventana(&self, app: &AppHandle) -> Result<(), String> {
        // Sin icono en el Dock ni entrada en Cmd+Tab.
        app.set_activation_policy(ActivationPolicy::Accessory)
            .map_err(|e| e.to_string())?;

        let ventana = app
            .get_webview_window(VENTANA)
            .ok_or("no existe la ventana principal")?;
        let panel = ventana
            .to_panel::<PanelMascota<Wry>>()
            .map_err(|e| e.to_string())?;

        panel
            .add_style_mask(NSWindowStyleMask::NonactivatingPanel)
            .map_err(|e| format!("{e:?}"))?;
        panel.set_level(PanelLevel::Floating.value());
        panel.set_hides_on_deactivate(false);
        panel.set_collection_behavior(
            CollectionBehavior::new()
                .can_join_all_spaces()
                .stationary()
                .ignores_cycle()
                .full_screen_auxiliary()
                .value(),
        );
        panel.order_front_regardless();
        Ok(())
    }

    fn abrir_caja(&self, app: &AppHandle) {
        let Ok(panel) = app.get_webview_panel(VENTANA) else {
            return;
        };
        ACEPTA_TECLADO.store(true, Ordering::Relaxed);
        panel.order_front_regardless();
        panel.make_key_window();
        // El teclado debe llegar al webview, no solo a la ventana.
        if let Some(ventana) = app.get_webview_window(VENTANA) {
            let _ = ventana.with_webview(|webview| unsafe {
                let ns_ventana = webview.ns_window() as *mut AnyObject;
                let wk_webview = webview.inner() as *mut AnyObject;
                if !ns_ventana.is_null() && !wk_webview.is_null() {
                    let _: bool = msg_send![ns_ventana, makeFirstResponder: wk_webview];
                }
            });
        }
    }

    fn cerrar_caja(&self, app: &AppHandle) {
        let Ok(panel) = app.get_webview_panel(VENTANA) else {
            return;
        };
        ACEPTA_TECLADO.store(false, Ordering::Relaxed);
        // Un panel no activador devuelve el teclado a la ventana de la app
        // activa cuando sale de pantalla. Se retira y se vuelve a poner en el
        // mismo paso para que la mascota siga visible; como ya no acepta
        // teclado, vuelve sin él.
        panel.hide();
        panel.order_front_regardless();
    }

    fn segundos_inactivo(&self) -> f64 {
        // Solo dice cuánto hace de la última entrada; no qué se tecleó, y no
        // requiere ningún permiso.
        const ESTADO_SESION_COMBINADA: i32 = 0;
        const CUALQUIER_ENTRADA: u32 = u32::MAX;
        unsafe { CGEventSourceSecondsSinceLastEventType(ESTADO_SESION_COMBINADA, CUALQUIER_ENTRADA) }
    }

    fn carpeta_config(&self) -> Option<PathBuf> {
        let casa = PathBuf::from(std::env::var_os("HOME")?);
        casa.is_absolute().then(|| casa.join(".config").join("mascota"))
    }

    fn ocultar_ventana(&self, app: &AppHandle) {
        if let Ok(panel) = app.get_webview_panel(VENTANA) {
            panel.hide();
        }
    }

    fn mostrar_ventana(&self, app: &AppHandle) {
        if let Ok(panel) = app.get_webview_panel(VENTANA) {
            panel.order_front_regardless();
        }
    }

    fn icono_bandeja_monocromo(&self) -> bool {
        true
    }

    fn abrir_en_editor(&self, ruta: &Path) -> Result<(), String> {
        // `open -t`: el editor de texto por defecto. Ruta absoluta del
        // programa y argumentos fijos, sin intérprete de órdenes.
        let mut proceso = Command::new("/usr/bin/open")
            .arg("-t")
            .arg(ruta)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        std::thread::spawn(move || {
            let _ = proceso.wait();
        });
        Ok(())
    }

    fn preparar_consola(&self) {}

    fn ahora_local(&self) -> FechaHora {
        // SAFETY: `time` y `localtime_r` solo escriben en las variables locales.
        let tm = unsafe {
            let mut instante: libc::time_t = 0;
            libc::time(&mut instante);
            let mut tm: libc::tm = std::mem::zeroed();
            libc::localtime_r(&instante, &mut tm);
            tm
        };
        FechaHora {
            anio: tm.tm_year + 1900,
            mes: (tm.tm_mon + 1) as u8,
            dia: tm.tm_mday as u8,
            hora: tm.tm_hour as u8,
            minuto: tm.tm_min as u8,
            segundo: tm.tm_sec.min(59) as u8,
        }
    }

    fn archivos_privados(&self) {
        // SAFETY: `umask` solo cambia la máscara de permisos de este proceso.
        // Con ella, carpetas y archivos nuevos nacen sin acceso para otros
        // usuarios del equipo (700 y 600).
        unsafe { libc::umask(0o077) };
    }

    fn motor_web_disponible(&self) -> bool {
        // WebKit forma parte de macOS.
        true
    }

    fn avisar_fallo(&self, mensaje: &str) {
        eprintln!("{mensaje}");
    }

    fn diagnostico(&self, app: &AppHandle) -> String {
        let Some(hilo) = MainThreadMarker::new() else {
            return "fuera del hilo principal".into();
        };
        let panel_con_teclado = app
            .get_webview_panel(VENTANA)
            .map(|p| p.as_panel().isKeyWindow())
            .unwrap_or(false);
        let visible = app
            .get_webview_panel(VENTANA)
            .map(|p| p.is_visible())
            .unwrap_or(false);
        let app_activa = NSApplication::sharedApplication(hilo).isActive();
        let frontal = NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .and_then(|a| a.localizedName())
            .map(|n| n.to_string())
            .unwrap_or_default();
        format!(
            "panel_con_teclado={panel_con_teclado} visible={visible} mascota_es_app_activa={app_activa} app_frontal={frontal:?}"
        )
    }
}
