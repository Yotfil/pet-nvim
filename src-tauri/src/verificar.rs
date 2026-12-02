//! Modo `mascota --verificar`: compara el diccionario con la configuración
//! real de Neovim y escribe un informe. No abre ventanas y no modifica nada.
//! Solo se ejecuta cuando el usuario lo invoca; la app con ventana nunca.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::almacen::DICCIONARIO_INICIAL;
use crate::archivos::{Archivo, Carpeta};
use crate::nucleo::diccionario::interpretar;
use crate::nucleo::verificador::{comparar, extraer_volcado, redactar};

/// Script que vuelca los mapeos. Va dentro del binario: no se lee de ninguna
/// ruta que alguien pueda cambiar.
const VOLCADO_LUA: &str = include_str!("../recursos/volcado.lua");
const ESPERA_MAXIMA: Duration = Duration::from_secs(30);

pub const SALIDA_AL_DIA: i32 = 0;
pub const SALIDA_CON_HALLAZGOS: i32 = 1;
pub const SALIDA_NO_SE_PUDO: i32 = 2;

/// Ejecuta `nvim` (y nada más) con argumentos fijos, sin intérprete de
/// órdenes, y devuelve lo que escribe por su salida.
fn volcar_mapeos() -> Result<String, String> {
    // Lua no necesita los saltos de línea y `-c` recibe una sola línea.
    let script = VOLCADO_LUA.lines().map(str::trim).collect::<Vec<_>>().join(" ");
    let mut proceso = Command::new("nvim")
        .args(["--headless", "-V1", "-c"])
        .arg(format!("lua {script}"))
        .current_dir(std::env::temp_dir())
        // Si faltara algún plugin, que Neovim no intente descargarlo.
        .env("GIT_ALLOW_PROTOCOL", "file")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => "no se encuentra `nvim` en el PATH".to_string(),
            _ => format!("no se pudo ejecutar `nvim`: {error}"),
        })?;

    let leer = |mut flujo: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut datos = Vec::new();
            let _ = flujo.read_to_end(&mut datos);
            String::from_utf8_lossy(&datos).into_owned()
        })
    };
    let salida = leer(Box::new(proceso.stdout.take().ok_or("sin salida de `nvim`")?));
    let errores = leer(Box::new(proceso.stderr.take().ok_or("sin salida de errores de `nvim`")?));

    let inicio = Instant::now();
    let estado = loop {
        match proceso.try_wait() {
            Ok(Some(estado)) => break estado,
            Ok(None) if inicio.elapsed() > ESPERA_MAXIMA => {
                let _ = proceso.kill();
                let _ = proceso.wait();
                return Err(format!("`nvim` no terminó en {} segundos", ESPERA_MAXIMA.as_secs()));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(error) => return Err(format!("no se pudo esperar a `nvim`: {error}")),
        }
    };
    let salida = salida.join().unwrap_or_default();
    let errores = errores.join().unwrap_or_default();

    if let Some(fallo) = errores.lines().find(|l| l.starts_with("MASCOTA-ERROR")) {
        return Err(format!("el volcado de mapeos falló dentro de Neovim: {fallo}"));
    }
    if !salida.contains(crate::nucleo::verificador::MARCA_INICIO) {
        let pista: Vec<&str> = errores
            .lines()
            .filter(|l| l.contains("E5") || l.contains("Error") || l.contains("error"))
            .take(5)
            .collect();
        return Err(format!(
            "la configuración de Neovim no terminó de cargar ({estado}){}",
            if pista.is_empty() { String::new() } else { format!(":\n  {}", pista.join("\n  ")) }
        ));
    }
    Ok(salida)
}

/// Devuelve el código de salida del proceso.
pub fn ejecutar(carpeta: Option<&Carpeta>) -> i32 {
    let (texto, origen) = match carpeta.map(|c| (c, c.leer(Archivo::Atajos))) {
        Some((c, Ok(Some(texto)))) => (texto, c.ruta(Archivo::Atajos).display().to_string()),
        Some((_, Err(error))) => {
            eprintln!("No se puede leer el diccionario: {error}");
            return SALIDA_NO_SE_PUDO;
        }
        _ => (
            DICCIONARIO_INICIAL.to_string(),
            "el diccionario inicial (aún no existe atajos.toml)".to_string(),
        ),
    };
    println!("Diccionario: {origen}");

    let entradas = match interpretar(&texto) {
        Ok(entradas) => entradas,
        Err(error) => {
            eprintln!("El diccionario tiene un error y no se puede verificar — {error}");
            return SALIDA_NO_SE_PUDO;
        }
    };
    let volcado = match volcar_mapeos().and_then(|salida| extraer_volcado(&salida)) {
        Ok(volcado) => volcado,
        Err(motivo) => {
            eprintln!("No se pudo verificar: {motivo}.");
            return SALIDA_NO_SE_PUDO;
        }
    };
    println!("Neovim: {} ({} mapeos)\n", volcado.config, volcado.mapeos.len());

    let informe = comparar(&entradas, &volcado);
    println!("{}", redactar(&informe));
    if informe.hay_hallazgos() {
        SALIDA_CON_HALLAZGOS
    } else {
        SALIDA_AL_DIA
    }
}
