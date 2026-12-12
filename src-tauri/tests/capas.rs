//! Vigila la separación en capas: lo específico del sistema solo en
//! `plataforma/`, y el núcleo sin Tauri, sin disco y sin reloj.

use std::fs;
use std::path::{Path, PathBuf};

fn fuentes(carpeta: &Path, salida: &mut Vec<PathBuf>) {
    for entrada in fs::read_dir(carpeta).unwrap() {
        let ruta = entrada.unwrap().path();
        if ruta.is_dir() {
            fuentes(&ruta, salida);
        } else if ruta.extension().is_some_and(|e| e == "rs") {
            salida.push(ruta);
        }
    }
}

fn todas() -> Vec<PathBuf> {
    let mut salida = Vec::new();
    fuentes(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut salida);
    assert!(salida.len() > 10);
    salida
}

/// El código sin comentarios ni la parte de pruebas del archivo.
fn codigo(ruta: &Path) -> String {
    let texto = fs::read_to_string(ruta).unwrap();
    let sin_pruebas = texto.split("#[cfg(test)]\nmod pruebas").next().unwrap_or("");
    sin_pruebas
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn en(ruta: &Path, carpeta: &str) -> bool {
    ruta.components().any(|c| c.as_os_str() == carpeta)
}

#[test]
fn lo_especifico_del_sistema_solo_esta_en_plataforma() {
    for ruta in todas().iter().filter(|r| !en(r, "plataforma")) {
        let texto = codigo(ruta);
        for prohibido in ["target_os", "cfg(windows)", "cfg(unix)", "tauri_nspanel", "windows_sys", "libc::", "objc2"] {
            assert!(!texto.contains(prohibido), "{}: usa {prohibido} fuera de plataforma/", ruta.display());
        }
    }
}

#[test]
fn el_nucleo_no_usa_tauri_ni_disco_ni_reloj_ni_procesos() {
    let nucleo: Vec<_> = todas().into_iter().filter(|r| en(r, "nucleo")).collect();
    assert!(nucleo.len() >= 8);
    for ruta in nucleo {
        let texto = codigo(&ruta);
        for prohibido in ["tauri", "std::fs", "std::env", "std::process", "std::net", "SystemTime", "Instant", "crate::archivos", "crate::plataforma"] {
            assert!(!texto.contains(prohibido), "{}: el núcleo no puede usar {prohibido}", ruta.display());
        }
    }
}

#[test]
fn solo_un_modulo_toca_el_disco_y_solo_dos_lanzan_procesos() {
    for ruta in todas() {
        let texto = codigo(&ruta);
        let nombre = ruta.file_name().unwrap().to_string_lossy().to_string();
        if texto.contains("std::fs") || texto.contains("fs::") {
            assert_eq!(nombre, "archivos.rs", "{}: toda la E/S a disco pasa por archivos.rs", ruta.display());
        }
        if texto.contains("Command::new") || texto.contains("ShellExecuteW(") {
            assert!(
                nombre == "verificar.rs" || en(&ruta, "plataforma"),
                "{}: solo la verificación (nvim) y abrir el diccionario o la lista del shell lanzan programas",
                ruta.display()
            );
        }
        for prohibido in ["TcpStream", "TcpListener", "UdpSocket", "std::net"] {
            assert!(!texto.contains(prohibido), "{}: la app no usa la red ({prohibido})", ruta.display());
        }
    }
}
