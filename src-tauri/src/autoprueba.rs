//! Autoprueba de desarrollo (no existe en la compilación final). Con
//! `MASCOTA_AUTOPRUEBA=1` la app recorre sola sus pasos principales y escribe
//! en la salida lo que observa; termina sola. Exige `MASCOTA_CARPETA` para no
//! tocar nunca la carpeta de configuración real.

use std::thread::sleep;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};

use crate::archivos::Archivo;
use crate::{abrir_caja, cerrar_caja_interna, en_hilo_principal, ventana, Estado, VENTANA};

fn pausa(milisegundos: u64) {
    sleep(Duration::from_millis(milisegundos));
}

fn foco(app: &AppHandle, etapa: &'static str) {
    let copia = app.clone();
    let _ = app.run_on_main_thread(move || {
        let texto = copia.state::<Estado>().plataforma.diagnostico(&copia);
        println!("AUTOPRUEBA foco {etapa}: {texto}");
    });
    pausa(150);
}

/// Evalúa JavaScript en la interfaz y escribe su resultado.
fn interfaz(app: &AppHandle, etiqueta: &'static str, js: &str) {
    if let Some(ventana) = app.get_webview_window(VENTANA) {
        let _ = ventana.eval_with_callback(js, move |resultado| {
            println!("AUTOPRUEBA {etiqueta}: {resultado}");
        });
    }
    pausa(300);
}

/// Escribe en el campo de la caja como lo haría el teclado.
fn escribir(app: &AppHandle, texto: &str) {
    let js = format!(
        "(() => {{ const c = document.querySelector('.caja__campo'); c.value = {}; c.dispatchEvent(new Event('input')); }})()",
        serde_json::to_string(texto).unwrap()
    );
    if let Some(ventana) = app.get_webview_window(VENTANA) {
        let _ = ventana.eval(js);
    }
    pausa(400);
}

fn tecla(app: &AppHandle, tecla: &str) {
    let js = format!(
        "document.querySelector('.caja__campo').dispatchEvent(new KeyboardEvent('keydown', {{ key: '{tecla}', bubbles: true }}))"
    );
    if let Some(ventana) = app.get_webview_window(VENTANA) {
        let _ = ventana.eval(js);
    }
    pausa(400);
}

const RESUMEN: &str = "(() => { const t = (s) => [...document.querySelectorAll(s)].map((n) => n.textContent); \
    const caja = document.querySelector('.caja'); \
    return JSON.stringify({ vista: caja.dataset.vista, lista: caja.dataset.lista, pie: document.querySelector('.caja__pie').textContent, oculta: caja.hidden, campo: document.querySelector('.caja__campo').value, \
    enfocado: document.activeElement === document.querySelector('.caja__campo'), \
    grupos: t('.grupo__nombre').length, primeros: t('.resultado').slice(0, 3), total: t('.resultado').length, \
    vacio: document.querySelector('.caja__vacio').hidden ? null : document.querySelector('.caja__vacio').textContent, \
    aviso: document.querySelector('.caja__aviso').hidden ? null : document.querySelector('.caja__aviso').textContent, \
    entradas: document.getElementById('raiz').dataset.entradas }); })()";

fn tamano(app: &AppHandle, etapa: &'static str) {
    println!("AUTOPRUEBA ventana {etapa}: {:?}", ventana::tamano_logico(app));
}

pub fn lanzar(app: &AppHandle) {
    if std::env::var_os("MASCOTA_AUTOPRUEBA").is_none() {
        return;
    }
    if std::env::var_os("MASCOTA_CARPETA").is_none() {
        eprintln!("AUTOPRUEBA: falta MASCOTA_CARPETA (una carpeta temporal); no se ejecuta");
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        pausa(6000);
        let estado = app.state::<Estado>();
        let carpeta = estado.carpeta.clone().expect("MASCOTA_CARPETA");

        // 0. Lo que se leyó de estado.json al arrancar.
        let (atajo, posicion) = {
            let guardado = estado.guardado.lock().unwrap();
            (guardado.atajo.clone(), guardado.posicion)
        };
        println!(
            "AUTOPRUEBA arranque: atajo={atajo:?} registrado={} silenciada={} posicion={posicion:?} ventana_en={:?}",
            estado.atajo_registrado.load(std::sync::atomic::Ordering::SeqCst),
            estado.silenciada(),
            ventana::posicion_logica(&app),
        );
        interfaz(&app, "arranque interfaz", "document.querySelector('.mascota').dataset.estado");
        // La hoja de sprites se carga de verdad (la CSP no la bloquea).
        if let Some(ventana) = app.get_webview_window(VENTANA) {
            let _ = ventana.eval(
                "(() => { const u = getComputedStyle(document.querySelector('.mascota__sprite')).backgroundImage.slice(5, -2); \
                 const i = new Image(); i.onload = () => { document.body.dataset.hoja = i.naturalWidth + 'x' + i.naturalHeight + ' ' + new URL(u).protocol; }; \
                 i.onerror = () => { document.body.dataset.hoja = 'BLOQUEADA ' + u.slice(0, 30); }; i.src = u; })()",
            );
        }
        pausa(800);
        interfaz(&app, "hoja de sprites", "document.body.dataset.hoja");
        if std::env::var("MASCOTA_AUTOPRUEBA").as_deref() == Ok("arranque") {
            app.exit(0);
            return;
        }

        // 1. Reposo, seguridad de la interfaz.
        foco(&app, "reposo");
        tamano(&app, "reposo");
        interfaz(
            &app,
            "interfaz",
            "getComputedStyle(document.documentElement).getPropertyValue('--texto').trim() + ' mascotas=' + document.querySelectorAll('.mascota').length + ' prototipo_congelado=' + Object.isFrozen(Object.prototype)",
        );
        if let Some(ventana) = app.get_webview_window(VENTANA) {
            let antes = ventana.url().map(|u| u.to_string()).unwrap_or_default();
            let _ = ventana.eval("location.href = 'https://navegacion-bloqueada.invalid/'");
            let _ = ventana.eval("window.open('https://ventana-bloqueada.invalid/')");
            pausa(1500);
            let despues = ventana.url().map(|u| u.to_string()).unwrap_or_default();
            println!(
                "AUTOPRUEBA navegacion: bloqueada={} url={despues} ventanas={}",
                antes == despues,
                app.webview_windows().len()
            );
        }

        // 2. Abrir: grupos, búsqueda, elegir grupo.
        en_hilo_principal(&app, abrir_caja);
        pausa(800);
        foco(&app, "abierta");
        tamano(&app, "abierta");
        interfaz(&app, "caja vacia", RESUMEN);
        escribir(&app, "ocultar barra");
        interfaz(&app, "ocultar barra", RESUMEN);
        escribir(&app, "comandos");
        interfaz(&app, "comandos", RESUMEN);
        tecla(&app, "ArrowDown");
        tecla(&app, "ArrowDown");
        tecla(&app, "ArrowDown");
        tecla(&app, "Enter");
        interfaz(&app, "grupo elegido", RESUMEN);
        escribir(&app, "");
        interfaz(&app, "tras borrar", RESUMEN);

        // 2b. Menú de listas: ← → con la caja vacía o viendo un grupo, y la
        // búsqueda en las dos listas a la vez.
        interfaz(
            &app,
            "menu",
            "JSON.stringify({ oculto: document.querySelector('.menu').hidden, opciones: [...document.querySelectorAll('.menu__opcion')].map((b) => b.textContent + (b.getAttribute('aria-selected') === 'true' ? ' (activa)' : '')) })",
        );
        tecla(&app, "ArrowRight");
        interfaz(&app, "flecha derecha: grupos del shell", RESUMEN);
        tecla(&app, "ArrowDown");
        tecla(&app, "Enter");
        interfaz(&app, "grupo del shell", RESUMEN);
        tecla(&app, "ArrowLeft");
        interfaz(&app, "flecha izquierda desde un grupo: grupos de Neovim", RESUMEN);
        escribir(&app, "copiar");
        interfaz(
            &app,
            "copiar: resultados por lista, en orden",
            "JSON.stringify([...document.querySelectorAll('.resultado__grupo')].map((n) => n.textContent.split(' · ')[0]).reduce((c, l) => { if (c.at(-1)?.[0] === l) c.at(-1)[1] += 1; else c.push([l, 1]); return c; }, []))",
        );
        tecla(&app, "ArrowRight");
        interfaz(&app, "con texto escrito la flecha no cambia de lista", RESUMEN);
        escribir(&app, "");
        escribir(&app, "<img src=x onerror=alert(1)>");
        interfaz(&app, "marcado", RESUMEN);

        // 3. Sin resultado: con Enter y al cerrar, una sola línea por consulta.
        escribir(&app, "plegar código");
        interfaz(&app, "sin resultado", RESUMEN);
        tecla(&app, "Enter");
        tecla(&app, "Escape");
        pausa(800);
        foco(&app, "cerrada");
        tamano(&app, "cerrada");
        interfaz(&app, "cerrada", RESUMEN);
        println!("AUTOPRUEBA registro: {:?}", carpeta.leer(Archivo::SinResultado));

        // 4. Una búsqueda con resultados no se anota.
        en_hilo_principal(&app, abrir_caja);
        pausa(600);
        interfaz(&app, "reabierta", RESUMEN);
        escribir(&app, "guardar");
        en_hilo_principal(&app, cerrar_caja_interna);
        pausa(600);
        println!(
            "AUTOPRUEBA registro tras busqueda con resultados: {} linea(s)",
            carpeta.leer(Archivo::SinResultado).ok().flatten().unwrap_or_default().lines().count()
        );

        // 5. Editar el diccionario: se ve en la siguiente apertura.
        let original = carpeta.leer(Archivo::Atajos).ok().flatten().unwrap_or_default();
        let editado = format!(
            "{original}\n[[atajo]]\ngrupo = \"Prueba\"\nteclas = \"zz9\"\naccion = \"<img src=x onerror=alert(1)>\"\nclaves = [\"panelprueba\"]\n"
        );
        carpeta.escribir(Archivo::Atajos, &editado).unwrap();
        en_hilo_principal(&app, abrir_caja);
        pausa(600);
        escribir(&app, "panelprueba");
        interfaz(&app, "tras editar", RESUMEN);
        interfaz(&app, "marcado como texto", "document.querySelectorAll('.caja img').length + ' imagenes'");
        en_hilo_principal(&app, cerrar_caja_interna);
        pausa(500);

        // 6. Romper el diccionario: aviso y sigue con el contenido anterior.
        carpeta.escribir(Archivo::Atajos, &format!("{editado}\n[[atajo]]\ngrupo = \"roto\n")).unwrap();
        en_hilo_principal(&app, abrir_caja);
        pausa(600);
        escribir(&app, "panelprueba");
        interfaz(&app, "diccionario roto", RESUMEN);
        en_hilo_principal(&app, cerrar_caja_interna);
        pausa(500);

        // 6b. Romper también la lista del shell: un aviso por archivo, y sus
        // comandos anteriores se siguen encontrando.
        let shell = carpeta.leer(Archivo::Shell).ok().flatten().unwrap_or_default();
        carpeta.escribir(Archivo::Shell, &format!("{shell}\n[[atajo]]\ngrupo = \"roto\n")).unwrap();
        en_hilo_principal(&app, abrir_caja);
        pausa(600);
        escribir(&app, "renombrar");
        interfaz(&app, "shell roto", RESUMEN);
        en_hilo_principal(&app, cerrar_caja_interna);
        pausa(500);

        // 7. Mascota: clic, bocadillo, espaciado de frases.
        const MASCOTA: &str = "(() => { const b = document.querySelector('.bocadillo'); const m = document.querySelector('.mascota'); \
            return JSON.stringify({ estado: m.dataset.estado, oculta: m.classList.contains('mascota--oculta'), \
            bocadillo: b.hidden ? null : b.textContent, cuadro: m.dataset.cuadro, posicion: getComputedStyle(document.querySelector('.mascota__sprite')).backgroundPosition, \
            hoja: getComputedStyle(document.querySelector('.mascota__sprite')).backgroundImage.slice(0, 40) }); })()";
        let clic = "(() => { const m = document.querySelector('.mascota'); const o = { button: 0, buttons: 1, screenX: 5, screenY: 5, bubbles: true }; \
            m.dispatchEvent(new MouseEvent('mousedown', o)); m.dispatchEvent(new MouseEvent('mouseup', o)); })()";
        let evaluar = |js: &str| {
            if let Some(ventana) = app.get_webview_window(VENTANA) {
                let _ = ventana.eval(js);
            }
            pausa(500);
        };
        interfaz(&app, "mascota en reposo", MASCOTA);
        evaluar(clic);
        interfaz(&app, "tras clic", MASCOTA);
        foco(&app, "con bocadillo");
        tamano(&app, "con bocadillo");
        let _ = app.emit("disparador", "sin-pausa");
        pausa(500);
        interfaz(&app, "sin-pausa", MASCOTA);
        let _ = app.emit("disparador", "mediodia");
        pausa(500);
        interfaz(&app, "mediodia a los pocos segundos (descartado: sigue la frase anterior)", MASCOTA);
        let _ = app.emit("disparador", "no-existe");
        pausa(7000);
        interfaz(&app, "7 s despues", MASCOTA);
        tamano(&app, "sin bocadillo");

        // 8. Menú: silenciar, reactivar, ocultar y mostrar.
        crate::menu::al_elegir(&app, "silenciar-hora");
        pausa(600);
        interfaz(&app, "silenciada", MASCOTA);
        evaluar(clic);
        interfaz(&app, "clic silenciada", MASCOTA);
        println!("AUTOPRUEBA estado.json silenciada: {:?}", carpeta.leer(Archivo::Estado));
        crate::menu::al_elegir(&app, "reactivar");
        pausa(600);
        interfaz(&app, "reactivada", MASCOTA);
        crate::menu::al_elegir(&app, "alternar-mascota");
        pausa(600);
        foco(&app, "oculta");
        en_hilo_principal(&app, abrir_caja);
        pausa(700);
        foco(&app, "oculta con caja abierta");
        interfaz(&app, "oculta con caja abierta", MASCOTA);
        escribir(&app, "guardar");
        interfaz(&app, "busca estando oculta", RESUMEN);
        en_hilo_principal(&app, cerrar_caja_interna);
        pausa(700);
        foco(&app, "oculta tras cerrar");
        crate::menu::al_elegir(&app, "alternar-mascota");
        pausa(600);
        foco(&app, "mostrada");
        interfaz(&app, "mostrada", MASCOTA);
        println!("AUTOPRUEBA estado.json final: {:?}", carpeta.leer(Archivo::Estado));
        println!("AUTOPRUEBA frases.toml: {} bytes", carpeta.leer(Archivo::Frases).ok().flatten().unwrap_or_default().len());

        app.exit(0);
    });
}
