//! Capa de plataforma: todo lo que depende del sistema operativo vive aquí.
//! El resto de la app solo conoce el `trait` [`Plataforma`]; fuera de este
//! módulo no hay ningún `cfg(target_os)`.

use std::path::{Path, PathBuf};
use tauri::{AppHandle, Wry};

use crate::nucleo::tiempo::FechaHora;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

pub trait Plataforma: Send + Sync {
    /// Deja la ventana como debe estar en reposo: siempre encima, en todos los
    /// escritorios, sin aparecer en el Dock ni en la barra de tareas y sin
    /// quitar el foco al hacer clic en ella. Se llama una vez, al arrancar.
    fn preparar_ventana(&self, app: &AppHandle) -> Result<(), String>;

    /// Da el teclado a la ventana sin que la app anterior deje de ser la activa
    /// (o recordando cuál era, donde eso no es posible).
    fn abrir_caja(&self, app: &AppHandle);

    /// Devuelve el teclado a la ventana que lo tenía antes de `abrir_caja`.
    fn cerrar_caja(&self, app: &AppHandle);

    /// Segundos desde la última actividad de teclado o ratón en el sistema.
    /// No da acceso a qué se tecleó.
    fn segundos_inactivo(&self) -> f64;

    /// Carpeta de configuración de la mascota en este sistema.
    fn carpeta_config(&self) -> Option<PathBuf>;

    /// Quita la ventana de la pantalla (mascota oculta desde el menú).
    fn ocultar_ventana(&self, app: &AppHandle);

    /// Vuelve a poner la ventana en pantalla sin darle el foco.
    fn mostrar_ventana(&self, app: &AppHandle);

    /// El icono del área de iconos del sistema debe ser de un solo color (el
    /// sistema lo adapta al modo claro u oscuro).
    fn icono_bandeja_monocromo(&self) -> bool;

    /// Abre un archivo de texto con el editor por defecto del sistema. Solo
    /// se usa con el diccionario y la lista del shell, desde el menú.
    fn abrir_en_editor(&self, ruta: &Path) -> Result<(), String>;

    /// Conecta la salida del proceso a la terminal desde la que se lanzó
    /// (hace falta en Windows, donde la app no tiene consola).
    fn preparar_consola(&self);

    /// Fecha y hora locales del sistema.
    fn ahora_local(&self) -> FechaHora;

    /// Hace que lo que este proceso cree en disco a partir de ahora solo lo
    /// pueda leer su usuario (el registro de búsquedas es privado). No toca
    /// lo que ya existe.
    fn archivos_privados(&self);

    /// ¿Está el motor web del sistema? Sin él no se puede crear la ventana.
    fn motor_web_disponible(&self) -> bool;

    /// Cuenta al usuario un fallo que impide arrancar, de forma que lo vea
    /// aunque la app no tenga consola.
    fn avisar_fallo(&self, mensaje: &str);

    /// Estado del foco, para la autoprueba de desarrollo.
    fn diagnostico(&self, app: &AppHandle) -> String;
}

/// Registra en el constructor de la app lo que el sistema necesite (plugins
/// nativos) antes de arrancar.
pub fn registrar(constructor: tauri::Builder<Wry>) -> tauri::Builder<Wry> {
    #[cfg(target_os = "macos")]
    return macos::registrar(constructor);
    #[cfg(target_os = "windows")]
    return windows::registrar(constructor);
}

pub fn actual() -> Box<dyn Plataforma> {
    #[cfg(target_os = "macos")]
    return Box::new(macos::MacOs);
    #[cfg(target_os = "windows")]
    return Box::new(windows::Windows);
}
