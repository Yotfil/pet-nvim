//! Windows: no hay un panel que reciba teclado sin activarse. En reposo la
//! ventana lleva `WS_EX_NOACTIVATE` (un clic sobre la mascota no quita el
//! foco) y `WS_EX_TOOLWINDOW` (fuera de la barra de tareas y de Alt+Tab). Al
//! abrir la caja se recuerda la ventana que estaba en primer plano y al
//! cerrarla se le devuelve.

use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicIsize, Ordering};

use tauri::{AppHandle, Manager, Wry};
use windows_sys::Win32::Foundation::{HWND, SYSTEMTIME};
use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetSystemDirectoryW, GetTickCount};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowLongPtrW, IsWindow, MessageBoxW, SetForegroundWindow, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, GWL_EXSTYLE, MB_ICONERROR, MB_OK, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_HIDE,
    SW_SHOWNOACTIVATE, SW_SHOWNORMAL, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

use super::Plataforma;
use crate::nucleo::tiempo::FechaHora;

const VENTANA: &str = "principal";

/// Ventana que estaba en primer plano al abrir la caja (0 = ninguna).
static ANTERIOR: AtomicIsize = AtomicIsize::new(0);

pub fn registrar(constructor: tauri::Builder<Wry>) -> tauri::Builder<Wry> {
    constructor
}

fn manejador(app: &AppHandle) -> Option<HWND> {
    let ventana = app.get_webview_window(VENTANA)?;
    Some(ventana.hwnd().ok()?.0 as HWND)
}

/// Cambia los estilos extendidos de la ventana y hace que el sistema los aplique.
fn cambiar_estilo(ventana: HWND, poner: u32, quitar: u32) {
    // SAFETY: `ventana` es el manejador vivo de nuestra propia ventana.
    unsafe {
        let actual = GetWindowLongPtrW(ventana, GWL_EXSTYLE);
        let nuevo = (actual | poner as isize) & !(quitar as isize);
        if nuevo != actual {
            SetWindowLongPtrW(ventana, GWL_EXSTYLE, nuevo);
            SetWindowPos(
                ventana,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

fn a_utf16(texto: &OsStr) -> Vec<u16> {
    texto.encode_wide().chain(std::iter::once(0)).collect()
}

pub struct Windows;

impl Plataforma for Windows {
    fn preparar_ventana(&self, app: &AppHandle) -> Result<(), String> {
        let ventana = manejador(app).ok_or("no existe la ventana principal")?;
        cambiar_estilo(ventana, WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, WS_EX_APPWINDOW);
        Ok(())
    }

    fn abrir_caja(&self, app: &AppHandle) {
        let Some(ventana) = manejador(app) else {
            return;
        };
        // SAFETY: llamadas sin punteros propios; `ventana` es nuestra ventana.
        unsafe {
            let anterior = GetForegroundWindow();
            if anterior != ventana {
                ANTERIOR.store(anterior as isize, Ordering::SeqCst);
            }
            cambiar_estilo(ventana, 0, WS_EX_NOACTIVATE);
            // Pulsar el atajo global da a la app el derecho a tomar el primer plano.
            SetForegroundWindow(ventana);
        }
        if let Some(ventana) = app.get_webview_window(VENTANA) {
            let _ = ventana.set_focus();
        }
    }

    fn cerrar_caja(&self, app: &AppHandle) {
        let Some(ventana) = manejador(app) else {
            return;
        };
        cambiar_estilo(ventana, WS_EX_NOACTIVATE, 0);
        let anterior = ANTERIOR.swap(0, Ordering::SeqCst) as HWND;
        // SAFETY: `IsWindow` comprueba que la ventana recordada sigue existiendo.
        unsafe {
            if !anterior.is_null() && IsWindow(anterior) != 0 {
                SetForegroundWindow(anterior);
            }
        }
    }

    fn segundos_inactivo(&self) -> f64 {
        let mut ultima = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        // SAFETY: la estructura es local y lleva su tamaño. Solo da el
        // instante de la última entrada, no qué se tecleó.
        unsafe {
            if GetLastInputInfo(&mut ultima) == 0 {
                return 0.0;
            }
            f64::from(GetTickCount().wrapping_sub(ultima.dwTime)) / 1000.0
        }
    }

    fn carpeta_config(&self) -> Option<PathBuf> {
        let datos = PathBuf::from(std::env::var_os("APPDATA")?);
        datos.is_absolute().then(|| datos.join("mascota"))
    }

    fn ocultar_ventana(&self, app: &AppHandle) {
        if let Some(ventana) = manejador(app) {
            // SAFETY: `ventana` es nuestra ventana.
            unsafe { ShowWindow(ventana, SW_HIDE) };
        }
    }

    fn mostrar_ventana(&self, app: &AppHandle) {
        if let Some(ventana) = manejador(app) {
            // SAFETY: `ventana` es nuestra ventana.
            unsafe { ShowWindow(ventana, SW_SHOWNOACTIVATE) };
        }
    }

    fn icono_bandeja_monocromo(&self) -> bool {
        false
    }

    fn abrir_en_editor(&self, ruta: &Path) -> Result<(), String> {
        let abrir = a_utf16(OsStr::new("open"));
        let archivo = a_utf16(ruta.as_os_str());
        // SAFETY: todas las cadenas terminan en cero y viven durante la llamada.
        let resultado = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                abrir.as_ptr(),
                archivo.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if resultado as isize > 32 {
            return Ok(());
        }
        // Sin programa asociado a .toml: el Bloc de notas, con el archivo como
        // único argumento. Por su ruta completa en la carpeta del sistema, para
        // que no pueda colarse otro `notepad.exe` que esté antes en la búsqueda.
        let mut carpeta_sistema = [0u16; 260];
        // SAFETY: el búfer es local y se pasa con su tamaño.
        let largo = unsafe { GetSystemDirectoryW(carpeta_sistema.as_mut_ptr(), carpeta_sistema.len() as u32) } as usize;
        if largo == 0 || largo >= carpeta_sistema.len() {
            return Err("Windows no dio la carpeta del sistema para abrir el Bloc de notas".into());
        }
        let bloc = PathBuf::from(OsString::from_wide(&carpeta_sistema[..largo])).join("notepad.exe");
        let bloc = a_utf16(bloc.as_os_str());
        let mut entre_comillas = OsString::from("\"");
        entre_comillas.push(ruta.as_os_str());
        entre_comillas.push("\"");
        let argumento = a_utf16(&entre_comillas);
        // SAFETY: como arriba.
        let resultado = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                abrir.as_ptr(),
                bloc.as_ptr(),
                argumento.as_ptr(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if resultado as isize > 32 {
            Ok(())
        } else {
            Err(format!("Windows no pudo abrir el archivo (código {})", resultado as isize))
        }
    }

    fn preparar_consola(&self) {
        // SAFETY: sin argumentos propios. Si no hay consola, no hace nada.
        unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }

    fn ahora_local(&self) -> FechaHora {
        // SAFETY: `GetLocalTime` rellena la estructura local.
        let t = unsafe {
            let mut t: SYSTEMTIME = std::mem::zeroed();
            GetLocalTime(&mut t);
            t
        };
        FechaHora {
            anio: i32::from(t.wYear),
            mes: t.wMonth as u8,
            dia: t.wDay as u8,
            hora: t.wHour as u8,
            minuto: t.wMinute as u8,
            segundo: t.wSecond.min(59) as u8,
        }
    }

    fn archivos_privados(&self) {
        // `%APPDATA%` ya es privada de cada usuario.
    }

    fn motor_web_disponible(&self) -> bool {
        // El instalador no descarga WebView2: si falta, hay que decirlo.
        tauri::webview_version().is_ok()
    }

    fn avisar_fallo(&self, mensaje: &str) {
        let texto = a_utf16(OsStr::new(mensaje));
        let titulo = a_utf16(OsStr::new("Mascota"));
        // SAFETY: las dos cadenas terminan en cero y viven durante la llamada.
        unsafe { MessageBoxW(std::ptr::null_mut(), texto.as_ptr(), titulo.as_ptr(), MB_OK | MB_ICONERROR) };
    }

    fn diagnostico(&self, app: &AppHandle) -> String {
        let ventana = manejador(app);
        // SAFETY: sin argumentos.
        let frontal = unsafe { GetForegroundWindow() };
        format!("ventana_en_primer_plano={}", ventana == Some(frontal))
    }
}
