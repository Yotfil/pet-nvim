//! Composición de la app: une el núcleo, la plataforma y la interfaz web.

mod almacen;
mod archivos;
#[cfg(debug_assertions)]
mod autoprueba;
mod menu;
mod nucleo;
mod plataforma;
mod reloj;
mod seguridad;
mod textos;
mod ventana;
mod verificar;

use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut, ShortcutState};

use almacen::{Almacen, Diccionario};
use archivos::{Archivo, Carpeta};
use nucleo::estado::{self, EstadoGuardado};
use nucleo::frases::{self, Frases};
use nucleo::geometria::Anclaje;
use nucleo::registro;
use plataforma::Plataforma;

pub(crate) const VENTANA: &str = "principal";

pub(crate) struct Estado {
    pub plataforma: Box<dyn Plataforma>,
    pub carpeta: Option<Carpeta>,
    pub almacen: Almacen,
    pub caja_abierta: AtomicBool,
    /// La mascota está oculta desde el menú (no se guarda entre arranques).
    pub oculta: AtomicBool,
    /// Frases leídas de `frases.toml` al arrancar.
    pub frases: Frases,
    /// Por qué no se pudieron usar las frases del usuario, si pasó.
    pub aviso_frases: Option<String>,
    pub ventana: ventana::EstadoVentana,
    /// Lo que se guarda en `estado.json`.
    pub guardado: Mutex<EstadoGuardado>,
    /// `false` si el sistema rechazó el atajo global (otra app lo usa).
    pub atajo_registrado: AtomicBool,
}

impl Estado {
    pub fn silenciada(&self) -> bool {
        self.guardado.lock().unwrap().silencio_hasta.is_some_and(|hasta| hasta > segundos_desde_1970())
    }

    /// Cambia el estado guardado y lo escribe en `estado.json`.
    pub fn guardar(&self, cambio: impl FnOnce(&mut EstadoGuardado)) {
        let mut guardado = self.guardado.lock().unwrap();
        cambio(&mut guardado);
        if let Some(carpeta) = &self.carpeta {
            if let Err(error) = carpeta.escribir(Archivo::Estado, &estado::serializar(&guardado)) {
                eprintln!("No se pudo guardar el estado: {error}");
            }
        }
    }
}

pub(crate) fn segundos_desde_1970() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Lo que la interfaz necesita saber del estado de la app.
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct EstadoApp {
    /// Milisegundos desde 1970 hasta los que está silenciada, o nada.
    silencio_hasta: Option<u64>,
    oculta: bool,
    /// Problema con `frases.toml`, para mostrarlo en la caja.
    aviso_frases: Option<String>,
}

fn estado_app(estado: &Estado) -> EstadoApp {
    EstadoApp {
        silencio_hasta: estado.guardado.lock().unwrap().silencio_hasta.map(|s| s.saturating_mul(1000)),
        oculta: estado.oculta.load(Ordering::SeqCst),
        aviso_frases: estado.aviso_frases.clone(),
    }
}

pub(crate) fn emitir_estado(app: &AppHandle) {
    let _ = app.emit("estado-cambiado", estado_app(&app.state::<Estado>()));
}

/// Silencia la mascota hasta ese instante (segundos desde 1970) o la reactiva.
pub(crate) fn silenciar_hasta(app: &AppHandle, hasta: Option<u64>) {
    app.state::<Estado>().guardar(|guardado| guardado.silencio_hasta = hasta);
    menu::actualizar(app);
    emitir_estado(app);
}

/// Oculta o muestra la mascota. Oculta, el atajo global sigue abriendo la caja.
pub(crate) fn alternar_mascota(app: &AppHandle) {
    let estado: State<Estado> = app.state();
    let oculta = !estado.oculta.fetch_xor(true, Ordering::SeqCst);
    emitir_estado(app);
    menu::actualizar(app);
    en_hilo_principal(app, if oculta { ocultar_si_procede } else { mostrar_ventana });
}

fn ocultar_si_procede(app: &AppHandle) {
    let estado: State<Estado> = app.state();
    if estado.oculta.load(Ordering::SeqCst) && !estado.caja_abierta.load(Ordering::SeqCst) {
        estado.plataforma.ocultar_ventana(app);
    }
}

fn mostrar_ventana(app: &AppHandle) {
    app.state::<Estado>().plataforma.mostrar_ventana(app);
}

pub(crate) fn abrir_caja(app: &AppHandle) {
    let estado: State<Estado> = app.state();
    if estado.caja_abierta.swap(true, Ordering::SeqCst) {
        return;
    }
    if estado.oculta.load(Ordering::SeqCst) {
        estado.plataforma.mostrar_ventana(app);
    }
    // El diccionario se vuelve a leer aquí, al abrir: así una edición del
    // archivo se ve en la siguiente apertura sin vigilar nada en segundo plano.
    if estado.almacen.recargar_si_cambio() {
        let _ = app.emit("diccionario-cambiado", estado.almacen.diccionario());
    }
    let _ = app.emit("caja-abierta", ());
    estado.plataforma.abrir_caja(app);
}

pub(crate) fn cerrar_caja_interna(app: &AppHandle) {
    let estado: State<Estado> = app.state();
    if !estado.caja_abierta.swap(false, Ordering::SeqCst) {
        return;
    }
    estado.plataforma.cerrar_caja(app);
    ocultar_si_procede(app);
    let _ = app.emit("caja-cerrada", ());
}

fn alternar_caja(app: &AppHandle) {
    let abierta = app.state::<Estado>().caja_abierta.load(Ordering::SeqCst);
    if abierta {
        cerrar_caja_interna(app);
    } else {
        abrir_caja(app);
    }
}

/// Lo que toca ventanas nativas se ejecuta siempre en el hilo principal.
pub(crate) fn en_hilo_principal(app: &AppHandle, accion: fn(&AppHandle)) {
    let copia = app.clone();
    let _ = app.run_on_main_thread(move || accion(&copia));
}

// ── Órdenes que la interfaz puede pedir. Ninguna recibe rutas, órdenes ni
//    direcciones; la lista está cerrada en build.rs y en la capability. ──

#[tauri::command]
fn obtener_diccionario(estado: State<Estado>) -> Diccionario {
    estado.almacen.diccionario()
}

#[tauri::command]
fn obtener_frases(estado: State<Estado>) -> Frases {
    estado.frases.clone()
}

#[tauri::command]
fn obtener_estado(estado: State<Estado>) -> EstadoApp {
    estado_app(&estado)
}

#[tauri::command]
fn cerrar_caja(app: AppHandle) {
    en_hilo_principal(&app, cerrar_caja_interna);
}

#[tauri::command]
fn registrar_sin_resultado(estado: State<Estado>, consulta: String) {
    let Some(carpeta) = &estado.carpeta else {
        return;
    };
    if let Some(linea) = registro::linea_sin_resultado(estado.plataforma.ahora_local(), &consulta) {
        if let Err(error) = carpeta.anexar_linea(Archivo::SinResultado, &linea) {
            eprintln!("No se pudo anotar la búsqueda sin resultado: {error}");
        }
    }
}

#[tauri::command]
fn ajustar_ventana(
    app: AppHandle,
    ancho: f64,
    alto: f64,
    mascota_ancho: f64,
    mascota_alto: f64,
) -> Result<Anclaje, String> {
    ventana::ajustar(&app, (mascota_ancho, mascota_alto), (ancho, alto))
}

/// Carpeta de configuración de la mascota. Solo en compilaciones de
/// desarrollo se puede desviar con `MASCOTA_CARPETA`, para probar sin tocar la
/// carpeta real.
fn carpeta_config(plataforma: &dyn Plataforma) -> Option<Carpeta> {
    #[cfg(debug_assertions)]
    if let Some(ruta) = std::env::var_os("MASCOTA_CARPETA") {
        return Some(Carpeta::nueva(ruta.into()));
    }
    plataforma.carpeta_config().map(Carpeta::nueva)
}

/// Frases iniciales, embebidas en el binario.
const FRASES_INICIALES: &str = include_str!("../recursos/frases.toml");

/// Lee `frases.toml` (lo crea con las iniciales si no existe). Si no es
/// válido o es desmesurado, se usan las iniciales, el archivo se deja como
/// está y se devuelve el aviso para mostrarlo.
fn leer_frases(carpeta: Option<&Carpeta>) -> (Frases, Option<String>) {
    let iniciales = frases::interpretar(FRASES_INICIALES, &Frases::new()).expect("las frases iniciales son válidas");
    let Some(carpeta) = carpeta else {
        return (iniciales, None);
    };
    let leidas = carpeta
        .crear_si_falta(Archivo::Frases, FRASES_INICIALES)
        .and_then(|_| carpeta.leer(Archivo::Frases))
        .map_err(|error| error.to_string())
        .and_then(|texto| match texto {
            Some(texto) => frases::interpretar(&texto, &iniciales),
            None => Ok(iniciales.clone()),
        });
    match leidas {
        Ok(frases) => (frases, None),
        Err(error) => (
            iniciales,
            Some(format!("{}: {error}; se usan las frases iniciales", Archivo::Frases.nombre())),
        ),
    }
}

/// Interpreta un atajo global escrito como `Ctrl+Shift+Space`. Solo se admite
/// si lleva algún modificador (una tecla suelta dejaría de poder escribirse en
/// todo el sistema) y si no es una tecla multimedia (vigilarlas exige
/// interceptar eventos de entrada, y con ello un permiso del sistema).
fn atajo_admitido(texto: &str) -> Option<Shortcut> {
    let atajo = Shortcut::from_str(texto).ok()?;
    let multimedia = matches!(
        atajo.key,
        Code::MediaPlay
            | Code::MediaPause
            | Code::MediaPlayPause
            | Code::MediaStop
            | Code::MediaTrackNext
            | Code::MediaTrackPrevious
            | Code::MediaFastForward
            | Code::MediaRewind
            | Code::MediaRecord
            | Code::MediaSelect
            | Code::AudioVolumeUp
            | Code::AudioVolumeDown
            | Code::AudioVolumeMute
    );
    (!atajo.mods.is_empty() && !multimedia).then_some(atajo)
}

fn leer_estado_guardado(carpeta: Option<&Carpeta>) -> EstadoGuardado {
    let texto = carpeta
        .and_then(|c| c.leer(Archivo::Estado).ok().flatten())
        .unwrap_or_default();
    estado::interpretar(&texto, segundos_desde_1970(), |atajo| atajo_admitido(atajo).is_some())
}

pub fn run() {
    let plataforma = plataforma::actual();
    let carpeta = carpeta_config(plataforma.as_ref());

    // Modo de línea de órdenes: verificar el diccionario y salir, sin ventanas.
    if std::env::args().skip(1).any(|argumento| argumento == "--verificar") {
        plataforma.preparar_consola();
        std::process::exit(verificar::ejecutar(carpeta.as_ref()));
    }

    // Desde aquí, lo que la app cree en disco es solo de su usuario. Va después
    // de `--verificar` para que Neovim no herede el cambio.
    plataforma.archivos_privados();

    let guardado = leer_estado_guardado(carpeta.as_ref());
    let atajo = atajo_admitido(&guardado.atajo)
        .or_else(|| atajo_admitido(estado::ATAJO_POR_DEFECTO))
        .expect("el atajo por defecto es válido");

    // Una sola mascota a la vez: si ya hay una abierta, esta no hace nada. Va
    // antes de tocar ningún archivo, el atajo global o el icono del menú.
    let _cerrojo = match carpeta.as_ref().map(Carpeta::reservar) {
        Some(Ok(None)) => return,
        Some(Ok(Some(cerrojo))) => Some(cerrojo),
        Some(Err(error)) => {
            eprintln!("No se pudo comprobar si la mascota ya está abierta: {error}");
            None
        }
        None => None,
    };

    // Sin motor web no hay ventana, y Tauri abortaría sin decir nada.
    if !plataforma.motor_web_disponible() {
        plataforma.avisar_fallo(textos::FALTA_MOTOR_WEB);
        std::process::exit(3);
    }

    let (frases, aviso_frases) = leer_frases(carpeta.as_ref());

    let constructor = tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _atajo, evento| {
                    if evento.state() == ShortcutState::Pressed {
                        en_hilo_principal(app, alternar_caja);
                    }
                })
                .build(),
        )
        .manage(Estado {
            almacen: Almacen::iniciar(carpeta.clone()),
            frases,
            aviso_frases,
            oculta: AtomicBool::new(false),
            carpeta,
            plataforma,
            caja_abierta: AtomicBool::new(false),
            ventana: ventana::EstadoVentana::nuevo(guardado.posicion),
            guardado: Mutex::new(guardado),
            atajo_registrado: AtomicBool::new(false),
        })
        .invoke_handler(tauri::generate_handler![
            obtener_diccionario,
            obtener_frases,
            obtener_estado,
            cerrar_caja,
            registrar_sin_resultado,
            ajustar_ventana
        ])
        .setup(move |app| {
            // Tauri aborta si esto devuelve un error, y en Windows la app no
            // tiene consola donde verlo: se avisa aquí y se sale.
            if let Err(error) = preparar(app.handle(), atajo) {
                app.state::<Estado>().plataforma.avisar_fallo(&textos::no_arranca(&error.to_string()));
                std::process::exit(1);
            }
            Ok(())
        });

    if let Err(error) = plataforma::registrar(constructor).run(tauri::generate_context!()) {
        plataforma::actual().avisar_fallo(&textos::no_arranca(&error.to_string()));
        std::process::exit(1);
    }
}

/// Crea la ventana, el atajo global, el menú y el reloj.
fn preparar(app: &AppHandle, atajo: Shortcut) -> Result<(), Box<dyn std::error::Error>> {
    let estado: State<Estado> = app.state();
    ventana::crear(app)?;
    estado.plataforma.preparar_ventana(app)?;
    match app.global_shortcut().register(atajo) {
        Ok(()) => estado.atajo_registrado.store(true, Ordering::SeqCst),
        Err(error) => eprintln!("No se pudo registrar el atajo global: {error}"),
    }
    menu::crear(app)?;
    reloj::lanzar(app);
    #[cfg(debug_assertions)]
    autoprueba::lanzar(app);
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::archivos::pruebas::Temporal;

    #[test]
    fn las_frases_iniciales_cubren_todos_los_disparadores() {
        let (frases, aviso) = leer_frases(None);
        assert!(aviso.is_none());
        for disparador in frases::DISPARADORES {
            assert!(frases[disparador].len() >= 4, "{disparador}");
        }
    }

    #[test]
    fn crea_frases_toml_si_no_existe_y_lee_las_del_usuario() {
        let t = Temporal::nueva();
        assert_eq!(leer_frases(Some(&t.0)), leer_frases(None));
        assert_eq!(t.0.leer(Archivo::Frases).unwrap().unwrap(), FRASES_INICIALES);

        t.0.escribir(Archivo::Frases, "sin-pausa = [\"Mi frase propia\"]\n").unwrap();
        let (frases, aviso) = leer_frases(Some(&t.0));
        assert!(aviso.is_none());
        assert_eq!(frases["sin-pausa"], ["Mi frase propia"]);
        assert_eq!(frases["clic"], leer_frases(None).0["clic"], "lo que falta, de las iniciales");
    }

    #[test]
    fn con_frases_toml_invalido_usa_las_iniciales_y_no_toca_el_archivo() {
        let t = Temporal::nueva();
        t.0.escribir(Archivo::Frases, "clic = [\"sin cerrar").unwrap();
        let (frases, aviso) = leer_frases(Some(&t.0));
        assert_eq!(frases, leer_frases(None).0);
        assert!(aviso.unwrap().starts_with("frases.toml: "));
        assert_eq!(t.0.leer(Archivo::Frases).unwrap().unwrap(), "clic = [\"sin cerrar");
    }

    #[test]
    fn un_frases_toml_de_mas_de_1_mb_se_rechaza_con_aviso() {
        let t = Temporal::nueva();
        t.0.escribir(Archivo::Frases, &format!("clic = [\"guau\"]\n#{}", "x".repeat(1024 * 1024))).unwrap();
        let (frases, aviso) = leer_frases(Some(&t.0));
        assert_eq!(frases, leer_frases(None).0);
        assert!(aviso.unwrap().contains("máximo"));
    }

    #[test]
    fn el_atajo_global_exige_modificador_y_no_admite_teclas_multimedia() {
        assert!(atajo_admitido(estado::ATAJO_POR_DEFECTO).is_some());
        assert!(atajo_admitido("Alt+Space").is_some());
        assert!(atajo_admitido("Ctrl+Shift+KeyK").is_some());
        for malo in ["", "KeyA", "Space", "F5", "MediaPlayPause", "Ctrl+MediaPlayPause", "Shift+AudioVolumeUp", "Ctrl+Nada"] {
            assert!(atajo_admitido(malo).is_none(), "{malo}");
        }
    }

    #[test]
    fn un_estado_json_corrupto_no_impide_arrancar() {
        let t = Temporal::nueva();
        t.0.escribir(Archivo::Estado, "{ esto no es json").unwrap();
        assert_eq!(leer_estado_guardado(Some(&t.0)), EstadoGuardado::default());
        t.0.escribir(Archivo::Estado, r#"{"atajo": "MediaPlayPause"}"#).unwrap();
        assert_eq!(leer_estado_guardado(Some(&t.0)).atajo, estado::ATAJO_POR_DEFECTO);
        t.0.escribir(Archivo::Estado, r#"{"atajo": "Hiper+Nada", "posicion": {"x": 40, "y": 50}}"#).unwrap();
        let estado = leer_estado_guardado(Some(&t.0));
        assert_eq!(estado.atajo, estado::ATAJO_POR_DEFECTO, "un atajo que no se reconoce no se usa");
        assert_eq!(estado.posicion, Some((40.0, 50.0)));
        t.0.escribir(Archivo::Estado, r#"{"atajo": "Alt+Shift+KeyM"}"#).unwrap();
        assert_eq!(leer_estado_guardado(Some(&t.0)).atajo, "Alt+Shift+KeyM");
    }
}
