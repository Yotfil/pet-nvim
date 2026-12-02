//! Comprueba la forma de la configuración de seguridad. Si alguien añade un
//! permiso, un plugin o un origen que abre la superficie de la app, falla.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn json(ruta: &str) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(raiz().join(ruta)).unwrap()).unwrap()
}

/// Permisos de Tauri que la interfaz puede tener. Las órdenes propias
/// (`allow-…`) se comprueban aparte contra la lista de `build.rs`.
const PERMISOS_DE_TAURI: [&str; 3] = [
    "core:event:allow-listen",
    "core:event:allow-unlisten",
    "core:window:allow-start-dragging",
];

/// Único plugin de Tauri admitido.
const PLUGINS_ADMITIDOS: [&str; 1] = ["tauri-plugin-global-shortcut"];

#[test]
fn las_capabilities_solo_dan_ordenes_propias_y_eventos() {
    let construccion = fs::read_to_string(raiz().join("build.rs")).unwrap();
    let mut vistas = 0;
    for entrada in fs::read_dir(raiz().join("capabilities")).unwrap() {
        let ruta = entrada.unwrap().path();
        let capability: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&ruta).unwrap()).unwrap();
        vistas += 1;

        assert_eq!(capability["windows"], serde_json::json!(["principal"]), "{ruta:?}");
        assert!(capability.get("webviews").is_none(), "{ruta:?}");
        assert!(capability.get("remote").is_none(), "sin orígenes remotos: {ruta:?}");
        assert_ne!(capability["local"], serde_json::json!(false), "{ruta:?}");

        for permiso in capability["permissions"].as_array().unwrap() {
            let permiso = permiso.as_str().expect("permisos sin ámbitos ni objetos");
            if let Some(orden) = permiso.strip_prefix("allow-") {
                let orden = orden.replace('-', "_");
                assert!(
                    construccion.contains(&format!("\"{orden}\"")),
                    "la orden {orden} no está declarada en build.rs"
                );
            } else {
                assert!(
                    PERMISOS_DE_TAURI.contains(&permiso),
                    "permiso no admitido en {ruta:?}: {permiso}"
                );
            }
        }
    }
    assert_eq!(vistas, 1, "una sola capability");
}

#[test]
fn la_configuracion_cierra_la_interfaz() {
    let config = json("tauri.conf.json");
    let app = &config["app"];
    assert_eq!(app["withGlobalTauri"], serde_json::json!(false));
    assert_eq!(app["security"]["capabilities"], serde_json::json!(["principal"]));
    assert!(app["security"].get("assetProtocol").is_none());
    assert!(app["security"].get("dangerousDisableAssetCspModification").is_none());
    assert!(config.get("plugins").is_none(), "sin configuración de plugins (updater, etc.)");

    for ventana in app["windows"].as_array().unwrap() {
        assert_eq!(ventana["create"], serde_json::json!(false), "la ventana se crea en Rust, con la navegación cerrada");
        assert!(ventana.get("url").is_none());
        assert_ne!(ventana["devtools"], serde_json::json!(true));
    }

    let csp = app["security"]["csp"].as_str().expect("falta la CSP");
    assert!(csp.contains("default-src 'none'"));
    for prohibido in ["unsafe-inline", "unsafe-eval", "*", "https:", "data:", "blob:", "ws:", "wss:"] {
        assert!(!csp.contains(prohibido), "la CSP no puede contener {prohibido}");
    }
    let origenes_http: Vec<&str> = csp.split_whitespace().filter(|p| p.starts_with("http")).collect();
    assert_eq!(origenes_http, ["http://ipc.localhost"], "solo el canal interno de Tauri");
}

#[test]
fn sin_plugins_de_archivos_shell_red_ni_actualizacion() {
    let cargo: toml::Table = fs::read_to_string(raiz().join("Cargo.toml")).unwrap().parse().unwrap();
    let mut nombres: Vec<String> = Vec::new();
    let mut recoger = |tabla: Option<&toml::Value>| {
        if let Some(tabla) = tabla.and_then(|t| t.as_table()) {
            nombres.extend(tabla.keys().cloned());
        }
    };
    recoger(cargo.get("dependencies"));
    if let Some(objetivos) = cargo.get("target").and_then(|t| t.as_table()) {
        for objetivo in objetivos.values() {
            recoger(objetivo.get("dependencies"));
        }
    }
    for nombre in &nombres {
        if nombre.starts_with("tauri-plugin-") {
            assert!(PLUGINS_ADMITIDOS.contains(&nombre.as_str()), "plugin no admitido: {nombre}");
        }
    }

    let caracteristicas = cargo["dependencies"]["tauri"]["features"].as_array().unwrap();
    for c in caracteristicas {
        let c = c.as_str().unwrap();
        assert!(
            !["devtools", "protocol-asset", "native-tls", "rustls-tls", "unstable"].contains(&c),
            "característica de tauri no admitida: {c}"
        );
    }
}

/// Ninguna librería de red llega al binario de macOS ni al de Windows.
#[test]
fn sin_librerias_de_red_en_el_binario() {
    const DE_RED: [&str; 12] = [
        "reqwest", "hyper", "ureq", "curl", "isahc", "attohttpc", "minreq", "tungstenite",
        "native-tls", "rustls", "h2", "socket2",
    ];
    for objetivo in ["aarch64-apple-darwin", "x86_64-apple-darwin", "x86_64-pc-windows-msvc"] {
        let salida = Command::new(env!("CARGO"))
            .args(["tree", "--offline", "--edges", "normal,build", "--prefix", "none", "--format", "{p}", "--target", objetivo])
            .current_dir(raiz())
            .output()
            .unwrap();
        assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stderr));
        let arbol = String::from_utf8(salida.stdout).unwrap();
        assert!(arbol.lines().count() > 50, "árbol de dependencias vacío");
        for linea in arbol.lines() {
            let nombre = linea.split_whitespace().next().unwrap_or("");
            assert!(!DE_RED.contains(&nombre), "{nombre} llega al binario de {objetivo}");
        }
    }
}

#[test]
fn el_instalador_de_windows_es_por_usuario_y_no_descarga_nada() {
    let config = json("tauri.conf.json");
    let windows = &config["bundle"]["windows"];
    assert_eq!(windows["nsis"]["installMode"], serde_json::json!("currentUser"), "sin privilegios de administrador");
    assert_eq!(windows["webviewInstallMode"]["type"], serde_json::json!("skip"), "no descarga WebView2");
    assert!(config["bundle"].get("createUpdaterArtifacts").is_none());
}
