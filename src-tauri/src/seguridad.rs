//! Reglas de seguridad que se aplican al crear la ventana.

use tauri::Url;

/// La interfaz solo puede estar en su propio origen: el paquete de la app o,
/// durante el desarrollo, el servidor local de Vite. Cualquier otro destino se
/// rechaza, así que la ventana no puede navegar a una web.
pub fn navegacion_permitida(destino: &Url, servidor_dev: Option<&Url>) -> bool {
    // El origen propio nunca lleva puerto: con uno, `tauri.localhost` sería un
    // servidor cualquiera de este equipo.
    let propio = destino.port().is_none()
        && match destino.scheme() {
            // macOS: tauri://localhost
            "tauri" => destino.host_str() == Some("localhost"),
            // Windows: http(s)://tauri.localhost
            "http" | "https" => destino.host_str() == Some("tauri.localhost"),
            _ => false,
        };
    if propio {
        return true;
    }
    servidor_dev.is_some_and(|dev| {
        destino.scheme() == dev.scheme()
            && destino.host_str() == dev.host_str()
            && destino.port_or_known_default() == dev.port_or_known_default()
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn url(texto: &str) -> Url {
        Url::parse(texto).unwrap()
    }

    #[test]
    fn permite_el_paquete_de_la_app() {
        assert!(navegacion_permitida(&url("tauri://localhost/index.html"), None));
        assert!(navegacion_permitida(&url("http://tauri.localhost/"), None));
        assert!(navegacion_permitida(&url("https://tauri.localhost/"), None));
    }

    #[test]
    fn rechaza_todo_lo_demas() {
        for destino in [
            "https://example.com/",
            "http://localhost:1420/",
            "http://127.0.0.1:1420/",
            "file:///etc/passwd",
            "tauri://otro/",
            "tauri://localhost:8080/",
            "http://tauri.localhost:8080/",
            "https://tauri.localhost:8443/",
            "https://tauri.localhost.example.com/",
            "data:text/html,hola",
            "javascript:alert(1)",
            "about:blank",
        ] {
            assert!(!navegacion_permitida(&url(destino), None), "{destino}");
        }
    }

    #[test]
    fn el_servidor_de_desarrollo_solo_si_se_indica() {
        let dev = url("http://127.0.0.1:1420");
        assert!(navegacion_permitida(&url("http://127.0.0.1:1420/src/main.ts"), Some(&dev)));
        assert!(!navegacion_permitida(&url("http://127.0.0.1:9999/"), Some(&dev)));
        assert!(!navegacion_permitida(&url("https://example.com/"), Some(&dev)));
    }
}
