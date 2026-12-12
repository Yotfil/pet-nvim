//! Las listas de la caja en memoria (los atajos de Neovim y los comandos del
//! shell): las crea la primera vez, las carga y las vuelve a leer cuando su
//! archivo cambia, conservando de cada una la última versión válida.

use std::sync::Mutex;
use std::time::SystemTime;

use serde::Serialize;

use crate::archivos::{Archivo, Carpeta};
use crate::nucleo::diccionario::{interpretar, Atajo};

/// Diccionario inicial de atajos de Neovim, embebido en el binario.
pub const DICCIONARIO_INICIAL: &str = include_str!("../recursos/atajos.toml");
/// Lista inicial de comandos del shell, embebida en el binario.
pub const SHELL_INICIAL: &str = include_str!("../recursos/shell.toml");

/// Las listas, en el orden del menú de la caja: nombre, archivo y contenido
/// inicial. Todas tienen el mismo formato.
const LISTAS: [(&str, Archivo, &str); 2] = [
    ("Neovim", Archivo::Atajos, DICCIONARIO_INICIAL),
    ("Shell", Archivo::Shell, SHELL_INICIAL),
];

/// Una lista del menú de la caja.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Lista {
    pub nombre: &'static str,
    /// Última versión válida de las entradas.
    pub entradas: Vec<Atajo>,
    /// Problema del archivo actual, si lo hay, con su ubicación.
    pub error: Option<String>,
}

/// Lo que recibe la interfaz.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Diccionario {
    pub listas: Vec<Lista>,
}

struct Interno {
    diccionario: Diccionario,
    /// Fecha y tamaño de cada archivo la última vez que se leyó.
    huellas: [Option<(SystemTime, u64)>; LISTAS.len()],
}

pub struct Almacen {
    /// `None` si el sistema no da una carpeta de configuración: entonces se
    /// trabaja solo con el contenido inicial, en memoria.
    carpeta: Option<Carpeta>,
    interno: Mutex<Interno>,
}

impl Almacen {
    pub fn iniciar(carpeta: Option<Carpeta>) -> Self {
        let sin_carpeta = carpeta.is_none();
        let mut listas: Vec<Lista> = LISTAS
            .iter()
            .map(|&(nombre, _, inicial)| Lista {
                nombre,
                entradas: if sin_carpeta { interpretar(inicial).unwrap_or_default() } else { Vec::new() },
                error: None,
            })
            .collect();
        if sin_carpeta {
            listas[0].error =
                Some("No se encontró la carpeta de configuración: se usa el contenido inicial".into());
        }
        let almacen = Self {
            carpeta,
            interno: Mutex::new(Interno { diccionario: Diccionario { listas }, huellas: [None; LISTAS.len()] }),
        };
        almacen.recargar_si_cambio();
        almacen
    }

    pub fn diccionario(&self) -> Diccionario {
        self.interno.lock().unwrap().diccionario.clone()
    }

    /// Vuelve a leer cada archivo que cambió desde la última vez (o que falta:
    /// lo crea con su contenido inicial). Devuelve `true` si lo que ve la
    /// interfaz cambió.
    pub fn recargar_si_cambio(&self) -> bool {
        let Some(carpeta) = &self.carpeta else {
            return false;
        };
        let mut cerrojo = self.interno.lock().unwrap();
        let interno = &mut *cerrojo;
        let mut cambio = false;

        for (indice, &(_, archivo, inicial)) in LISTAS.iter().enumerate() {
            // Nunca pisa un archivo existente.
            let creado = carpeta.crear_si_falta(archivo, inicial);
            let huella = carpeta.huella(archivo);
            if huella.is_some() && huella == interno.huellas[indice] {
                continue;
            }

            let leido = match creado {
                Err(error) => Err(error.to_string()),
                Ok(_) => match carpeta.leer(archivo) {
                    Ok(Some(texto)) => interpretar(&texto).map_err(|e| e.to_string()),
                    Ok(None) => Err(format!("no existe {}", archivo.nombre())),
                    Err(error) => Err(error.to_string()),
                },
            };
            let lista = &mut interno.diccionario.listas[indice];
            let anterior = lista.clone();
            match leido {
                Ok(entradas) => {
                    lista.entradas = entradas;
                    lista.error = None;
                }
                // Se conserva la última versión válida y se expone el error.
                Err(error) => lista.error = Some(format!("{}: {error}", archivo.nombre())),
            }
            interno.huellas[indice] = huella;
            cambio |= *lista != anterior;
        }
        cambio
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::archivos::pruebas::Temporal;

    const VALIDO: &str = "[[atajo]]\ngrupo='Modos'\nteclas='v'\naccion='Modo visual'\n";

    fn neovim(almacen: &Almacen) -> Lista {
        almacen.diccionario().listas[0].clone()
    }

    fn shell(almacen: &Almacen) -> Lista {
        almacen.diccionario().listas[1].clone()
    }

    #[test]
    fn el_primer_arranque_crea_el_archivo_con_el_diccionario_inicial() {
        let t = Temporal::nueva();
        let almacen = Almacen::iniciar(Some(t.0.clone()));
        assert_eq!(t.0.leer(Archivo::Atajos).unwrap().unwrap(), DICCIONARIO_INICIAL);
        let d = neovim(&almacen);
        assert!(d.error.is_none());
        assert!(d.entradas.len() >= 120);
        assert_eq!(t.0.leer(Archivo::Shell).unwrap().unwrap(), SHELL_INICIAL);
        assert!(shell(&almacen).error.is_none());
        assert!(shell(&almacen).entradas.len() >= 100);
    }

    #[test]
    fn las_listas_son_neovim_y_shell_en_ese_orden() {
        let nombres: Vec<_> = Almacen::iniciar(None).diccionario().listas.into_iter().map(|l| l.nombre).collect();
        assert_eq!(nombres, ["Neovim", "Shell"]);
    }

    #[test]
    fn cada_lista_se_recarga_y_falla_por_separado() {
        let t = Temporal::nueva();
        t.0.escribir(Archivo::Atajos, VALIDO).unwrap();
        t.0.escribir(Archivo::Shell, VALIDO).unwrap();
        let almacen = Almacen::iniciar(Some(t.0.clone()));
        assert_eq!((neovim(&almacen).entradas.len(), shell(&almacen).entradas.len()), (1, 1));

        let roto = format!("{VALIDO}\n[[atajo]]\ngrupo='Modos'\nteclas='V\n");
        t.0.escribir(Archivo::Shell, &roto).unwrap();
        assert!(almacen.recargar_si_cambio());
        assert!(neovim(&almacen).error.is_none(), "el error de una lista no salpica a la otra");
        let error = shell(&almacen).error.unwrap();
        assert!(error.contains("shell.toml") && error.contains("línea 8"), "{error}");
        assert_eq!(shell(&almacen).entradas.len(), 1, "sigue la última versión válida");

        let editado = format!("{VALIDO}\n[[atajo]]\ngrupo='Archivos'\nteclas='ls'\naccion='Listar'\n");
        t.0.escribir(Archivo::Shell, &editado).unwrap();
        assert!(almacen.recargar_si_cambio());
        assert_eq!(shell(&almacen).entradas.len(), 2);
        assert!(shell(&almacen).error.is_none());
        assert!(!almacen.recargar_si_cambio(), "sin cambios no se recarga");
    }

    #[test]
    fn un_archivo_existente_no_se_toca() {
        let t = Temporal::nueva();
        t.0.escribir(Archivo::Atajos, VALIDO).unwrap();
        let almacen = Almacen::iniciar(Some(t.0.clone()));
        assert_eq!(t.0.leer(Archivo::Atajos).unwrap().unwrap(), VALIDO);
        assert_eq!(neovim(&almacen).entradas.len(), 1);
    }

    #[test]
    fn una_edicion_valida_sustituye_el_contenido() {
        let t = Temporal::nueva();
        t.0.escribir(Archivo::Atajos, VALIDO).unwrap();
        let almacen = Almacen::iniciar(Some(t.0.clone()));
        assert!(!almacen.recargar_si_cambio(), "sin cambios no se recarga");

        let editado = VALIDO.replace("accion='Modo visual'", "accion='Modo visual'\nclaves=['panel']");
        t.0.escribir(Archivo::Atajos, &editado).unwrap();
        assert!(almacen.recargar_si_cambio());
        let d = neovim(&almacen);
        assert_eq!(d.entradas[0].claves, ["panel"]);
        assert!(d.error.is_none());
    }

    #[test]
    fn una_edicion_invalida_conserva_la_anterior_y_expone_el_error() {
        let t = Temporal::nueva();
        t.0.escribir(Archivo::Atajos, VALIDO).unwrap();
        let almacen = Almacen::iniciar(Some(t.0.clone()));

        let roto = format!("{VALIDO}\n[[atajo]]\ngrupo='Modos'\nteclas='V\n");
        t.0.escribir(Archivo::Atajos, &roto).unwrap();
        assert!(almacen.recargar_si_cambio());
        let d = neovim(&almacen);
        assert_eq!(d.entradas.len(), 1, "sigue la última versión válida");
        let error = d.error.unwrap();
        assert!(error.contains("atajos.toml") && error.contains("línea 8"), "{error}");
        assert_eq!(t.0.leer(Archivo::Atajos).unwrap().unwrap(), roto, "el archivo defectuoso no se toca");

        t.0.escribir(Archivo::Atajos, VALIDO).unwrap();
        assert!(almacen.recargar_si_cambio());
        assert!(neovim(&almacen).error.is_none(), "al arreglarlo desaparece el aviso");
    }

    #[test]
    fn archivo_invalido_ya_al_arrancar() {
        let t = Temporal::nueva();
        t.0.escribir(Archivo::Atajos, "esto no es toml [").unwrap();
        let almacen = Almacen::iniciar(Some(t.0.clone()));
        let d = neovim(&almacen);
        assert!(d.entradas.is_empty() && d.error.is_some());
        assert_eq!(t.0.leer(Archivo::Atajos).unwrap().unwrap(), "esto no es toml [");
    }

    #[test]
    fn archivo_desmesurado_no_se_carga() {
        let t = Temporal::nueva();
        t.0.escribir(Archivo::Atajos, VALIDO).unwrap();
        let almacen = Almacen::iniciar(Some(t.0.clone()));
        let enorme = format!("{VALIDO}#{}\n", "x".repeat(1024 * 1024));
        t.0.escribir(Archivo::Atajos, &enorme).unwrap();
        assert!(almacen.recargar_si_cambio());
        let d = neovim(&almacen);
        assert_eq!(d.entradas.len(), 1);
        assert!(d.error.unwrap().contains("máximo"));
    }

    #[test]
    fn si_se_borra_el_archivo_se_vuelve_a_crear() {
        let t = Temporal::nueva();
        let almacen = Almacen::iniciar(Some(t.0.clone()));
        std::fs::remove_file(t.0.ruta(Archivo::Atajos)).unwrap();
        almacen.recargar_si_cambio();
        assert!(t.0.leer(Archivo::Atajos).unwrap().is_some());
        assert!(neovim(&almacen).error.is_none());
    }

    #[test]
    fn sin_carpeta_se_usa_el_diccionario_inicial() {
        let almacen = Almacen::iniciar(None);
        let d = neovim(&almacen);
        assert!(d.entradas.len() >= 120 && d.error.is_some());
        assert!(shell(&almacen).entradas.len() >= 100 && shell(&almacen).error.is_none(), "un solo aviso");
    }

    // ── Contenido del diccionario inicial ──

    fn inicial() -> Vec<Atajo> {
        interpretar(DICCIONARIO_INICIAL).expect("el diccionario inicial debe ser válido")
    }

    #[test]
    fn el_inicial_tiene_entre_250_y_300_entradas_con_todos_los_grupos() {
        let entradas = inicial();
        assert!((250..=300).contains(&entradas.len()), "{} entradas", entradas.len());
        let mut grupos: Vec<&str> = Vec::new();
        for e in &entradas {
            if !grupos.contains(&e.grupo.as_str()) {
                grupos.push(&e.grupo);
            }
        }
        assert_eq!(
            grupos,
            [
                "Moverte entre ventanas",
                "Archivos y búsqueda",
                "Dentro del buscador",
                "Dentro del explorador",
                "Guardar y salir",
                "Pestañas",
                "Barra de pestañas y de estado",
                "Código (LSP)",
                "TypeScript y Python",
                "Tareas y errores",
                "Git y GitHub",
                "Dentro de las listas de GitHub",
                "IA: Claude Code y Copilot",
                "Edición",
                "Buscar dentro de Neovim",
                "Interfaz",
                "Sesiones",
                "Plugins y herramientas",
                "Navegación entre líneas",
                "Moverte por el texto",
                "Modos",
                "Copiar y pegar",
                "Buscar y reemplazar",
                "Deshacer y rehacer",
            ]
        );
    }

    /// Cada atajo de la chuleta del usuario: (teclas, es propio ★).
    const CHULETA: [(&str, bool); 41] = [
        ("Ctrl + h", false),
        ("Ctrl + l", false),
        ("Ctrl + j / Ctrl + k", false),
        ("<leader> e", false),
        ("Ctrl + /", false),
        ("ss / sv", true),
        ("<leader> wd", false),
        ("<leader> <leader>", false),
        ("<leader> /", false),
        ("<leader> ,", false),
        ("<leader> fr", false),
        ("Shift + h / Shift + l", false),
        ("<leader> bd", false),
        ("<leader> w", true),
        ("<leader> q", true),
        ("<leader> Q", true),
        ("te", true),
        ("Tab / Shift + Tab", true),
        ("tw", true),
        ("gd", false),
        ("gr", false),
        ("K", false),
        ("<leader> ca", false),
        ("<leader> cr", false),
        ("<leader> cf", false),
        ("]d / [d", false),
        ("gcc", false),
        ("<leader> st", false),
        ("<leader> xx", false),
        ("<leader> gg", false),
        ("<leader> ac", false),
        ("<leader> aa", false),
        ("<leader> ad", false),
        ("<leader> af", false),
        ("<leader> ab", false),
        ("<leader> as", false),
        ("Ctrl + a", true),
        ("x", true),
        ("Alt + j / Alt + k", false),
        ("s", false),
        ("Esc", false),
    ];

    #[test]
    fn el_inicial_cubre_la_chuleta_y_marca_los_propios() {
        let entradas = inicial();
        for (teclas, propio) in CHULETA {
            let entrada = entradas
                .iter()
                .find(|e| e.teclas == teclas)
                .unwrap_or_else(|| panic!("falta en el diccionario: {teclas}"));
            assert_eq!(entrada.propio, propio, "marca ★ de {teclas}");
        }
        let propios = entradas.iter().filter(|e| e.propio).count();
        assert_eq!(propios, CHULETA.iter().filter(|(_, p)| *p).count(), "solo los ★ de la chuleta");
    }

    #[test]
    fn el_inicial_corrige_los_atajos_de_claude_code() {
        let entradas = inicial();
        let accion = |teclas: &str| &entradas.iter().find(|e| e.teclas == teclas).unwrap().accion;
        assert_eq!(accion("<leader> ac"), "Abrir o cerrar Claude Code");
        assert_eq!(accion("<leader> aa"), "Aceptar el diff de Claude Code");
        assert_eq!(accion("<leader> ad"), "Rechazar el diff de Claude Code");
        // Copilot está instalado y tiene sus entradas; lo desfasado era «Copilot Chat».
        assert!(!entradas.iter().any(|e| e.accion.to_lowercase().contains("copilot chat")));
    }

    #[test]
    fn el_vim_de_serie_y_el_lsp_no_son_mapeos_verificables() {
        let entradas = inicial();
        for teclas in ["gg", "G", "j / k", "u", "yy", "gd", "gr", "K", "<leader> ca", "<leader> cr"] {
            let e = entradas.iter().find(|e| e.teclas == teclas).unwrap();
            assert!(!e.mapeo, "{teclas} no debe verificarse");
        }
    }

    // ── Contenido de la lista inicial del shell ──

    #[test]
    fn el_shell_inicial_es_valido_y_tiene_todos_sus_grupos() {
        let entradas = interpretar(SHELL_INICIAL).expect("la lista inicial del shell debe ser válida");
        assert!((100..=200).contains(&entradas.len()), "{} entradas", entradas.len());
        let mut grupos: Vec<&str> = Vec::new();
        for e in &entradas {
            if !grupos.contains(&e.grupo.as_str()) {
                grupos.push(&e.grupo);
            }
        }
        assert_eq!(
            grupos,
            [
                "Moverte por carpetas",
                "Ver archivos",
                "Crear archivos y carpetas",
                "Copiar, mover y borrar",
                "Comodines",
                "Buscar texto (grep)",
                "Buscar archivos (find)",
                "Tuberías y redirección",
                "Ordenar y contar",
                "Permisos",
                "Tu equipo y la red",
                "Web (curl)",
                "Columnas y texto (cut, awk, tr)",
                "Ayuda, historial y teclas",
            ]
        );
    }

    #[test]
    fn el_shell_inicial_no_repite_comandos_ni_tiene_mapeos_de_neovim() {
        let entradas = interpretar(SHELL_INICIAL).unwrap();
        for (i, e) in entradas.iter().enumerate() {
            assert!(!entradas[..i].iter().any(|otra| otra.teclas == e.teclas), "repetido: {}", e.teclas);
            assert!(!e.mapeo && e.nvim.is_empty() && !e.propio, "{}", e.teclas);
            assert!(!e.claves.is_empty(), "sin sinónimos: {}", e.teclas);
        }
    }
}
