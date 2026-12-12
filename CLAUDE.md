# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

La conversación con el usuario es en español. El código, los nombres y los comentarios también.

## Qué es

Una mascota de escritorio (un perro en pixel art) para macOS, preparada para Windows, hecha con Tauri 2. Dos funciones, por orden de importancia:

1. **Guía de Neovim y del shell.** Ctrl + Shift + Espacio abre una caja; el usuario escribe palabras clave y la mascota responde con los atajos relacionados, al instante y sin red. `comandos` (o la caja vacía) muestra los grupos. Hay dos listas, **Neovim** y **Shell**, en un menú encima del campo que se recorre con ← →; la búsqueda mira siempre en las dos.
2. **Compañía.** Frases cómicas reactivas y espaciadas.

El valor está en los diccionarios (`atajos.toml` y `shell.toml`, editables a mano); la mascota es la interfaz. `README.md` explica el uso, los formatos de archivo y cómo cambiar el tema.

## Estado

Implementado el 2026-11-14 a partir del cambio de OpenSpec `openspec/changes/mascota-guia-nvim/` (propuesta, cuatro specs, diseño y tareas). Ese cambio es la fuente de verdad del comportamiento; `design.md` recoge además lo que cambió al implementar.

Desde el 2026-12-02 está publicado en `github.com/Yotfil/pet-nvim` (público, licencia MIT). Cada subida a `main` pasa por el CI (`.github/workflows/ci.yml`), que prueba y compila en macOS y en Windows. Hay una versión preliminar, `v0.1.0`, publicada a mano con los instaladores que generó el CI; el README enlaza directamente a sus archivos, así que hay que actualizar esos enlaces en cada versión. Los commits llevan la dirección `noreply` de GitHub (configurada en este repositorio), no un correo personal.

El 2026-12-12 se añadió la lista de comandos del shell y el menú de listas (grupo 13 de `tasks.md`; requisitos «Menú de listas» y «Lista de comandos del shell» en las specs). Probado con `pnpm test:local` y con la autoprueba; falta que una persona lo use en la app compilada.

`tasks.md` dice qué está hecho. Las comprobaciones a mano en macOS (foco, transparencia, arrastre, menú y el recorrido final de la app compilada) se hicieron el 2026-11-26 y pasaron. **Lo único sin marcar necesita a una persona**, no más código:

- **9.4 — Windows**: el código de Windows compila y pasa las pruebas en el CI, y hay instalador en la `v0.1.0`, pero nadie ha usado la app en un Windows real. Hace falta un equipo con Windows.

- **12.5 — Otro Mac**: tras la revisión del 2026-12-02 (grupo 12 de `tasks.md`), el paquete universal firmado ad hoc arranca aquí en sus dos arquitecturas, pero nadie lo ha descargado en otro Mac para ver qué dice Gatekeeper, ni se ha comprobado a mano que el arrastre sigue guardando la posición.

Pendiente de hacer (sí es código): **automatizar las versiones con el CI**, para que al crear una etiqueta `v…` se compile y se publique la versión con sus instaladores. Hoy el flujo solo tiene `contents: read` y no usa secretos; publicar exigirá `contents: write` en ese trabajo y nada más.

Si el foco dejara de volver a la terminal (por ejemplo, tras actualizar macOS o Tauri), el plan de reserva es la alternativa A de la decisión 2 del diseño; todo el cambio queda dentro de `src-tauri/src/plataforma/macos.rs`.

## Comandos

```sh
pnpm install
pnpm tauri dev                   # la app, recargando al editar
pnpm test                        # lint + pruebas web + pruebas Rust + auditorías (necesita red y cargo-audit)
pnpm test:local                  # lo mismo sin auditorías
pnpm test:web                    # solo Vitest;   una prueba: pnpm vitest run src/nucleo/buscar.test.ts -t "sinónimo"
pnpm test:rust                   # solo cargo;    una prueba: cargo test --manifest-path src-tauri/Cargo.toml nombre_de_la_prueba
pnpm lint                        # tsc + scripts/lint.mjs (reglas de seguridad propias)
pnpm sprites                     # regenera sprites.png de cada tema desde su sprites.txt
pnpm iconos                      # regenera los iconos de la app y de la bandeja desde el tema activo
pnpm tauri build --bundles app   # Mascota.app en src-tauri/target/release/bundle/macos/
pnpm empaquetar:mac              # Mascota.app universal y sin rutas personales, para llevarla a otro Mac
```

Autoprueba (solo compilaciones de desarrollo): la app recorre sola sus pasos y escribe lo que observa. Úsala para comprobar cambios en la app real.

```sh
MASCOTA_AUTOPRUEBA=1 MASCOTA_CARPETA=/tmp/mascota-prueba pnpm tauri dev
```

`MASCOTA_CARPETA` desvía la carpeta de configuración; sin ella la autoprueba no arranca, para no tocar nunca `~/.config/mascota/`. Para probar con la CSP final: `pnpm tauri build --debug --no-bundle` y ejecutar `src-tauri/target/debug/mascota` con las mismas variables.

Verificar el diccionario contra el Neovim real: `src-tauri/target/debug/mascota --verificar`.

## Arquitectura

Cuatro capas con dependencias en un solo sentido. Pruebas automáticas vigilan los límites (`src-tauri/tests/capas.rs`, `src/temas/temas.test.ts`, `scripts/lint.mjs`): si se rompen, fallan.

| Capa | Dónde | Regla |
|---|---|---|
| Núcleo | `src/nucleo/` (TS), `src-tauri/src/nucleo/` (Rust) | Funciones puras. Sin Tauri, DOM, disco ni reloj: todo llega por parámetros |
| Plataforma | `src-tauri/src/plataforma/{mod,macos,windows}.rs` | Único sitio con `cfg(target_os)` y APIs nativas. El resto solo ve el `trait Plataforma` |
| Interfaz | `src/interfaz/`, `src/main.ts` | Pinta lo que decide el núcleo. Sin colores, medidas ni imágenes propias |
| Tema | `src/temas/<tema>/` | Solo aspecto (CSS, sprites, `tema.json`). Se elige en la única línea de `src/temas/activo.ts` |

Reparto Rust / web: la **búsqueda** (`src/nucleo/buscar.ts`) y el **motor de frases** (`src/nucleo/frases.ts`) viven en la web porque se ejecutan en cada pulsación; Rust envía el diccionario entero una vez. Rust se queda con el disco, el atajo global, el menú, el reloj y la verificación.

Piezas que hay que conocer para tocar algo:

- `src/puente.ts` — único archivo web que importa Tauri. `puente-simulado.ts` es su doble para abrir la interfaz en un navegador con `pnpm dev`.
- `src-tauri/src/archivos.rs` — única puerta a disco. Solo conoce los cinco archivos del enum `Archivo`; ninguna función acepta una ruta. Límite de 1 MB.
- `src-tauri/src/lib.rs` — composición, estado y las seis órdenes que la interfaz puede pedir.
- `src-tauri/src/ventana.rs` + `nucleo/geometria.rs` — la ventana mide siempre lo visible y la mascota no se mueve de su sitio: en reposo la ventana **es** la mascota, y crece hacia donde haya hueco al abrir la caja o el bocadillo.
- `src-tauri/src/almacen.rs` — las listas en memoria (la constante `LISTAS`: nombre del menú, archivo y contenido inicial); cada una se relee al abrir la caja si su archivo cambió, conservando su última versión válida. Añadir una lista es una línea ahí, una variante en `Archivo` y su archivo en `recursos/`: la interfaz pinta las que lleguen.
- `src-tauri/recursos/` — lo que va embebido en el binario: las dos listas y las frases iniciales, y el script Lua de la verificación.

Añadir una orden nueva para la interfaz exige tres sitios: `generate_handler!` en `lib.rs`, la lista de `build.rs` y el permiso `allow-…` en `src-tauri/capabilities/principal.json`. Es deliberado.

## Restricciones que no se negocian

Decisiones del usuario; no relajarlas sin preguntarle.

- **Sin red.** Ni telemetría, ni actualizaciones, ni recursos remotos. No añadir plugins de Tauri (`fs`, `shell`, `http`, `updater`, `opener`…) ni librerías de red.
- **Sin permisos especiales** del sistema, y sin leer teclas, portapapeles ni otras ventanas.
- **Archivos solo en su carpeta de configuración** (`~/.config/mascota/`, `%APPDATA%\mascota\`).
- **La interfaz, encerrada**: CSP estricta sin `unsafe-inline`, navegación bloqueada, contenido pintado con `textContent` (nunca `innerHTML`), sin `localStorage` ni cookies.
- **La app con ventana no ejecuta programas**, salvo abrir su `atajos.toml` o su `shell.toml` desde el menú (lo segundo lo autorizó el usuario el 2026-12-12). `nvim` solo lo lanza `--verificar`.
- **Aspecto desacoplado** y **mismo comportamiento en Windows**.
- **Pocas dependencias, con versión exacta.** Sin framework de interfaz.

## Cosas que no son evidentes

- **La búsqueda literal no basta: hacen falta sinónimos.** El usuario piensa «barra lateral» y la acción dice «explorador de archivos». Por eso cada entrada tiene `claves`, y por eso existe `sin-resultado.log`.
- **← → solo cambian de lista con la caja vacía o viendo un grupo.** Con una búsqueda escrita mueven el cursor, y no hace falta cambiar: los resultados salen de las dos listas, primero los de la activa. Los botones del menú no reciben el foco (`tabIndex = -1` y `mousedown` anulado): si lo recibieran, el teclado dejaría de entrar en el campo.
- **`shell.toml` usa el formato de `atajos.toml`** (`[[atajo]]`, con el comando en `teclas`) para compartir parser, validación y avisos. `--verificar` sigue siendo solo de `atajos.toml`; el límite de 250–300 entradas de la spec también.
- **Los ★ son los atajos de `~/.config/nvim/lua/config/keymaps.lua`**; el resto son los de LazyVim. La config de Neovim solo se lee, nunca se modifica.
- **Los atajos de LSP (`gd`, `gr`, `K`, `<leader>ca`, `<leader>cr`) no se pueden verificar**: son locales al buffer y no existen sin un servidor conectado. Van sin `nvim`. Lo mismo vale para gitsigns (`]h`, `<leader>gh…`), los de un lenguaje (`<leader>cM`, `<leader>cv`), el autocompletado y las teclas de dentro del buscador, del explorador y de las listas de GitHub.
- **El diccionario cubre los plugins instalados** (ampliado el 2026-11-26 a 290 entradas; la spec admite hasta 300). Si el usuario instala un plugin o un extra de LazyVim, hay que añadir sus atajos a mano: `--verificar` avisa de los que cambian o desaparecen, pero solo echa en falta los definidos en su propia config.
- **En modo headless LazyVim no carga sus mapeos** (esperan a `VeryLazy`, que depende de `UIEnter`). El script de volcado dispara ese evento a mano.
- **`pnpm tauri build` completo intenta crear un `.dmg`**, que en macOS usa el Finder; para trabajar en local, `--bundles app`.
- **Las imágenes no se incrustan como `data:`** (`assetsInlineLimit: 0` en Vite): la CSP solo admite imágenes del propio paquete. Sin eso, el sprite desaparece en la app compilada aunque en desarrollo se vea.
- **Un error en el `setup` de Tauri es un `panic`**, y con `panic = "abort"` la app muere sin decir nada (en Windows no hay consola). Por eso `preparar` en `lib.rs` captura el error y avisa con `Plataforma::avisar_fallo`, y por eso se comprueba WebView2 antes de arrancar.
- **El paquete de macOS se firma ad hoc** (`signingIdentity: "-"`): sin eso solo queda firmado el binario, `codesign --verify` falla y otro Mac da la app por dañada. `pnpm empaquetar:mac` necesita `rustup target add x86_64-apple-darwin`.
- **`cargo audit` puede empezar a fallar sin tocar nada** (avisos nuevos en dependencias transitivas, como pasó el 2026-12-02 con `url` y `cookie`): se arregla con `cargo update -p <crate> --precise <versión>`; las directas siguen con versión exacta en `Cargo.toml`.
- **Rust está fijado en `rust-toolchain.toml`** (1.100.0) porque Tauri 2 actual no compila con el 1.87 del sistema.
- **Comprobar el destino Windows desde macOS** necesita un `llvm-rc` en el PATH (lo pide el script de compilación de Tauri); para un `cargo check` basta un sustituto que cree el archivo de salida vacío.
- **macOS no rechaza un atajo global que ya usa otra app.** Por eso, y porque el usuario lo pidió, solo puede haber una mascota abierta: `Carpeta::reservar` toma un cerrojo sobre `mascota.lock` y una segunda instancia termina sin hacer nada. Para probar con la del usuario abierta, usa `MASCOTA_CARPETA` (otra carpeta, otro cerrojo) y pon otro atajo en su `estado.json`.

## Entorno

macOS 27.2 en ARM. Node 24, pnpm 12, Rust vía rustup, Swift solo con Command Line Tools (sin Xcode). No hay bun ni go. Instalados para este proyecto: `cargo-audit` y `actionlint`.
