fn main() {
    // Lista cerrada de órdenes que la interfaz puede pedir. Cada una necesita
    // además su permiso `allow-…` en capabilities/principal.json.
    let atributos = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(&[
            "obtener_diccionario",
            "obtener_frases",
            "obtener_estado",
            "cerrar_caja",
            "registrar_sin_resultado",
            "ajustar_ventana",
        ]));
    tauri_build::try_build(atributos).expect("no se pudo preparar la compilación de Tauri");
}
