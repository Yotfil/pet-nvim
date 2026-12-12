//! Icono y menú en el área de iconos del sistema (barra de menús en macOS,
//! bandeja en Windows): silenciar, ocultar, abrir el diccionario o la lista de
//! comandos del shell y salir.

use std::sync::atomic::Ordering;

use tauri::image::Image;
use tauri::menu::{Menu, MenuBuilder, MenuItemBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};

use crate::archivos::Archivo;
use crate::nucleo::jornada::segundos_hasta_manana;
use crate::{alternar_mascota, segundos_desde_1970, silenciar_hasta, textos, Estado};

const ICONO: &str = "principal";
const SILENCIAR_HORA: &str = "silenciar-hora";
const SILENCIAR_MANANA: &str = "silenciar-manana";
const REACTIVAR: &str = "reactivar";
const ALTERNAR_MASCOTA: &str = "alternar-mascota";
const ABRIR_DICCIONARIO: &str = "abrir-diccionario";
const ABRIR_SHELL: &str = "abrir-shell";
const SALIR: &str = "salir";

fn construir(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let estado = app.state::<Estado>();
    let silenciada = estado.silenciada();
    let oculta = estado.oculta.load(Ordering::SeqCst);
    let mut menu = MenuBuilder::new(app);

    if !estado.atajo_registrado.load(Ordering::SeqCst) {
        let atajo = estado.guardado.lock().unwrap().atajo.clone();
        menu = menu
            .item(&MenuItemBuilder::with_id("aviso-atajo", textos::atajo_no_disponible(&atajo)).enabled(false).build(app)?)
            .separator();
    }
    if silenciada {
        menu = menu.item(&MenuItemBuilder::with_id(REACTIVAR, textos::REACTIVAR).build(app)?);
    }
    menu.item(&MenuItemBuilder::with_id(SILENCIAR_HORA, textos::SILENCIAR_HORA).build(app)?)
        .item(&MenuItemBuilder::with_id(SILENCIAR_MANANA, textos::SILENCIAR_MANANA).build(app)?)
        .separator()
        .item(
            &MenuItemBuilder::with_id(
                ALTERNAR_MASCOTA,
                if oculta { textos::MOSTRAR_MASCOTA } else { textos::OCULTAR_MASCOTA },
            )
            .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id(ABRIR_DICCIONARIO, textos::ABRIR_DICCIONARIO)
                .enabled(estado.carpeta.is_some())
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id(ABRIR_SHELL, textos::ABRIR_SHELL)
                .enabled(estado.carpeta.is_some())
                .build(app)?,
        )
        .separator()
        .item(&MenuItemBuilder::with_id(SALIR, textos::SALIR).build(app)?)
        .build()
}

pub fn crear(app: &AppHandle) -> tauri::Result<()> {
    let estado = app.state::<Estado>();
    let monocromo = estado.plataforma.icono_bandeja_monocromo();
    let icono = Image::from_bytes(if monocromo {
        include_bytes!("../icons/bandeja-plantilla.png")
    } else {
        include_bytes!("../icons/bandeja.png")
    })?;
    TrayIconBuilder::with_id(ICONO)
        .icon(icono)
        .icon_as_template(monocromo)
        .tooltip(textos::DESCRIPCION_ICONO)
        .menu(&construir(app)?)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, evento| al_elegir(app, evento.id().as_ref()))
        .build(app)?;
    Ok(())
}

/// Rehace el menú cuando cambia lo que debe mostrar (silencio, oculta).
pub fn actualizar(app: &AppHandle) {
    let copia = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let (Some(icono), Ok(menu)) = (copia.tray_by_id(ICONO), construir(&copia)) {
            let _ = icono.set_menu(Some(menu));
        }
    });
}

pub(crate) fn al_elegir(app: &AppHandle, opcion: &str) {
    let estado = app.state::<Estado>();
    match opcion {
        SILENCIAR_HORA => silenciar_hasta(app, Some(segundos_desde_1970() + 3600)),
        SILENCIAR_MANANA => {
            let faltan = segundos_hasta_manana(estado.plataforma.ahora_local());
            silenciar_hasta(app, Some(segundos_desde_1970() + faltan));
        }
        REACTIVAR => silenciar_hasta(app, None),
        ALTERNAR_MASCOTA => alternar_mascota(app),
        // Cada opción abre siempre el mismo archivo de la carpeta de
        // configuración: el archivo lo decide este código, nunca un dato.
        ABRIR_DICCIONARIO => abrir_lista(&estado, Archivo::Atajos),
        ABRIR_SHELL => abrir_lista(&estado, Archivo::Shell),
        SALIR => app.exit(0),
        _ => {}
    }
}

/// Abre con el editor por defecto el archivo de una de las listas de la caja.
fn abrir_lista(estado: &Estado, archivo: Archivo) {
    let Some(carpeta) = &estado.carpeta else {
        return;
    };
    // Lo crea con su contenido inicial si el usuario lo borró.
    estado.almacen.recargar_si_cambio();
    if let Err(error) = estado.plataforma.abrir_en_editor(&carpeta.ruta(archivo)) {
        eprintln!("No se pudo abrir {}: {error}", archivo.nombre());
    }
}
