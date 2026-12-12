//! Textos del menú del sistema, en un solo sitio.

pub const SILENCIAR_HORA: &str = "Silenciar 1 hora";
pub const SILENCIAR_MANANA: &str = "Silenciar hasta mañana";
pub const REACTIVAR: &str = "Reactivar";
pub const OCULTAR_MASCOTA: &str = "Ocultar mascota";
pub const MOSTRAR_MASCOTA: &str = "Mostrar mascota";
pub const ABRIR_DICCIONARIO: &str = "Abrir diccionario";
pub const ABRIR_SHELL: &str = "Abrir comandos del shell";
pub const SALIR: &str = "Salir";
pub const DESCRIPCION_ICONO: &str = "Mascota";

pub const FALTA_MOTOR_WEB: &str = "Mascota necesita «Microsoft Edge WebView2 Runtime» y este equipo no lo tiene. Instálalo desde la web de Microsoft y vuelve a abrir Mascota.";

pub fn no_arranca(detalle: &str) -> String {
    format!("Mascota no ha podido arrancar: {detalle}")
}

pub fn atajo_no_disponible(atajo: &str) -> String {
    format!("⚠ El atajo {atajo} no está disponible (lo usa otra app)")
}
