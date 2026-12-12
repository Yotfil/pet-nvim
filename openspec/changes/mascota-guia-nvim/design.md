# Design

## Context

Proyecto nuevo, sin código ni repositorio git. Motivación y alcance en `proposal.md`; comportamiento en `specs/`.

Restricciones observadas en la máquina del usuario:

- macOS 27.2 en ARM. Rust/cargo 1.87, Node 24 y pnpm 12 instalados. Tauri 2 actual exige Rust 1.90 o posterior: el proyecto fija Rust 1.100.0 en `rust-toolchain.toml` y `rustup` lo instala junto al del sistema, sin cambiarlo. Swift solo con Command Line Tools (sin Xcode): no se puede depender de un proyecto Xcode, pero Tauri compila con las Command Line Tools.
- La config de Neovim es LazyVim en `~/.config/nvim`. Los atajos propios están en `lua/config/keymaps.lua`; los de plugins en `lua/plugins/*.lua` y en los extras de LazyVim (`~/.local/share/nvim/lazy/LazyVim/...`). Se comprobó leyendo el extra `ai.claudecode` que la chuleta está desfasada en `<leader>aa`.
- La app estará abierta toda la jornada: el consumo en reposo importa más que el tiempo de arranque.
- Debe poder instalarse también en Windows. Desde esta máquina no se puede compilar ni probar el instalador de Windows: hace falta CI o un equipo con Windows.
- El usuario pide que la app no tenga acceso a nada más del equipo y que el diseño visual se pueda cambiar con facilidad.

## Goals / Non-Goals

**Goals:**

- Que abrir, consultar y cerrar la caja sea más rápido que cambiar de ventana: sin clics y con el foco de vuelta en la terminal.
- Que el diccionario sea el centro: un archivo que el usuario entiende y edita, compartido por la app y por el verificador con un único parser.
- Que la lógica con reglas (búsqueda, espaciado de frases, verificación) se pueda probar sin abrir ventanas.
- Que cambiar el aspecto (personaje, estilo) toque solo la carpeta del tema, y que soportar otro sistema toque solo el módulo de plataforma.
- Que la superficie de ataque sea la mínima: la interfaz solo puede pedir un conjunto cerrado de operaciones sin parámetros peligrosos.

**Non-Goals:**

- Índices, búsqueda difusa o ranking elaborado: con ~290 entradas el recorrido lineal sobra.
- Edición del diccionario desde la interfaz.
- Firma de código, notarización y actualización automática: los instaladores son para uso propio. Sin firma, Windows SmartScreen y macOS Gatekeeper mostrarán un aviso la primera vez.
- Linux.
- Arranque automático al iniciar sesión (se puede añadir después con un plugin).

## Decisions

### 1. Primero un prototipo del foco, antes de todo lo demás

El mayor riesgo es que, al cerrar la caja, el foco no vuelva a la terminal. La primera tarea construye solo eso: ventana, atajo global, campo de texto, `Esc`. Si falla, cambia la técnica de ventana (decisión 2) antes de haber construido nada encima.

### 2. Foco: panel no activador en macOS, restaurar la ventana anterior en Windows

**macOS.** La ventana de Tauri se convierte en un `NSPanel` con estilo *non-activating* (plugin `tauri-nspanel`), y la app usa la política de activación *Accessory* (sin Dock ni Cmd+Tab). Un panel así puede recibir teclado sin que la app se convierta en la activa, de modo que la terminal sigue siendo la app activa y, al ocultar el panel, macOS le devuelve el teclado sin hacer nada más. Es la técnica habitual de los lanzadores tipo Spotlight.

- *Alternativa A — ventana normal + `NSApp.hide()` al cerrar:* más simple, pero activa la app al abrir (parpadeo en la terminal, cambios de Space) y la vuelta del foco depende de qué considere macOS "app anterior".
- *Alternativa B — recordar la app frontal y reactivarla a mano:* funciona pero puede traer al frente otra ventana de esa app, no la que tenía el foco.

Se usa A como plan de reserva si el prototipo demuestra que el panel no recibe teclado en el webview.

**Windows.** No existe un equivalente al panel no activador que además reciba teclado. En reposo la ventana lleva el estilo `WS_EX_NOACTIVATE` (los clics sobre el perro no quitan el foco) y `WS_EX_TOOLWINDOW` (fuera de la barra de tareas y de Alt+Tab). Al abrir la caja se guarda la ventana en primer plano (`GetForegroundWindow`), se retira `WS_EX_NOACTIVATE` y se activa la ventana; pulsar el atajo global da a la app el derecho a tomar el primer plano. Al cerrar se restaura el estilo y se devuelve el primer plano a la ventana guardada (`SetForegroundWindow`).

**Técnica que quedó en macOS (implementada el 2026-11-14).** El panel no activador, con dos ajustes respecto a lo previsto:

- El panel solo acepta ser la ventana con teclado mientras la caja está abierta (`canBecomeKeyWindow` consulta un indicador). En reposo no puede serlo, y por eso un clic o un arrastre sobre la mascota no quitan el foco.
- Para devolver el teclado al cerrar, el panel se retira de pantalla y se vuelve a poner en el mismo paso del hilo principal (`orderOut` + `orderFrontRegardless`): al salir, macOS devuelve el teclado a la ventana de la app activa, y como el panel ya no acepta teclado vuelve sin él. La mascota no llega a desaparecer.

Comprobado de forma automática: al abrir, el panel tiene el teclado y la app frontal sigue siendo la que era; al cerrar, lo suelta. Comprobado a mano el 2026-11-26 (tareas 1.3 y 1.4): se escribe en la caja sin hacer clic, la siguiente tecla tras `Esc` la recibe Neovim en la terminal (y también otra app), y un clic en la mascota no quita el foco. No hizo falta la alternativa A.

Ambas técnicas quedan detrás de la misma interfaz de plataforma (decisión 10); el resto de la app solo conoce "abrir caja" y "cerrar caja".

### 3. Una sola ventana para mascota, bocadillo y caja

Una ventana transparente, anclada por su esquina inferior, que crece hacia arriba cuando hay bocadillo o caja y se ajusta al contenido visible (para no tapar clics en zonas transparentes). Evita sincronizar la posición de dos ventanas al arrastrar.

- *Alternativa — dos ventanas (mascota y caja):* aísla mejor el foco, pero duplica la gestión de posición. Se reconsidera solo si la decisión 2 obliga.

### 4. Reparto Rust / web

- **Rust (`src-tauri/`)**: leer y validar el diccionario y las frases, vigilar cambios del archivo, registro de búsquedas sin resultado, atajo global, icono y menú del sistema, tiempo de inactividad del sistema, estado persistente (posición, silencio) y el modo `--verificar`.
- **Web (`src/`, TypeScript sin framework)**: dibujar el perro, el bocadillo y la caja; la búsqueda y el motor de frases como módulos puros.

La búsqueda vive en el lado web porque filtra en cada pulsación: Rust envía el diccionario completo una vez (y de nuevo cuando cambia) y el filtrado no cruza el puente. No se usa framework de interfaz: son tres vistas pequeñas y cada dependencia pesa en una app residente.

### 5. Diccionario en TOML

```toml
[[atajo]]
grupo  = "Moverte entre ventanas"
teclas = "<leader> e"
accion = "Abrir o cerrar el explorador de archivos"
claves = ["barra", "lateral", "sidebar", "arbol", "ocultar", "mostrar"]
propio = false          # ★, opcional (por defecto false)
nvim   = ["<leader>e"]  # opcional: teclas en notación de Neovim que comprueba el verificador
desc   = ["Explorer Snacks (root dir)"]  # opcional: descripción de Neovim dada por buena, una por tecla de `nvim`
mapeo  = true           # opcional: por defecto true si hay `nvim`; false para que la verificación se salte la entrada
```

- Una entrada puede llevar varias teclas (`"Ctrl + j / Ctrl + k"` → `nvim = ["<C-j>", "<C-k>"]`), y cada una tiene su propia descripción en Neovim: por eso `desc` es una lista paralela a `nvim` (se admite un texto suelto cuando hay una sola tecla).
- `mapeo` se deduce de la presencia de `nvim`, para que no puedan contradecirse; `mapeo = true` sin `nvim` es un error del archivo.

- TOML frente a YAML: no depende de la indentación (el error típico al editar a mano), los mensajes de error traen línea y columna, y el crate `toml` está mantenido (`serde_yaml` está archivado).
- `teclas` es texto para humanos ("Ctrl + j / Ctrl + k"); `nvim` lleva las mismas teclas en notación de Neovim, una por mapeo. Separarlos evita adivinar la notación a partir del texto.
- El orden de los grupos y de las entradas en pantalla es el del archivo.
- Ubicación: `atajos.toml` en la carpeta de configuración (`~/.config/mascota/` en macOS, `%APPDATA%\mascota\` en Windows), junto a `frases.toml`, `sin-resultado.log` y `estado.json`. La ruta la resuelve un único módulo; el resto del código no construye rutas. El diccionario inicial va embebido en el binario y se copia si el archivo no existe.
- Recarga: al abrir la caja se compara la fecha de modificación y el tamaño del archivo con los de la última carga, y si cambiaron se vuelve a leer; si la nueva versión no valida, se conserva la anterior y se guarda el error para mostrarlo en la caja. Es lo que pide la spec ("la siguiente apertura de la caja refleja su contenido actual") sin un vigilante en segundo plano: ni dependencia nueva ni actividad con la app en reposo.

### 6. Búsqueda

Función pura `buscar(consulta, entradas) -> vista`, donde la vista es *grupos*, *resultados* o *vacío*:

1. Normalizar consulta y campos: minúsculas y sin diacríticos (NFD y quitar marcas).
2. Consulta vacía o `comandos` → vista de grupos.
3. Partir la consulta en palabras; una entrada coincide si todas aparecen como subcadena en `accion + claves + teclas + grupo`.
4. Orden: primero las que coinciden sin contar el grupo, luego las que necesitan el grupo; estable respecto al archivo.

El texto normalizado de cada entrada se calcula una vez al cargar el diccionario.

Añadido el 2026-12-12, con la lista de comandos del shell: `buscar(consulta, indice, activa)` recibe además la lista elegida en el menú. La vista de grupos es la de esa lista; la búsqueda recorre todas y ordena primero por lista (la activa delante) y, dentro de cada una, como en el punto 4. Rust envía `{ listas: [{ nombre, entradas, error }] }` en vez de un único diccionario, y `almacen.rs` guarda de cada lista su huella, su última versión válida y su error. La lista del shell reutiliza el formato y el parser de `atajos.toml` (el comando va en `teclas`) en lugar de un formato propio: menos código y los mismos avisos de error, a cambio de un nombre de campo que no describe bien un comando. Las flechas ← → solo cambian de lista cuando no hay una búsqueda escrita, para no quitarle al campo el movimiento del cursor; como la búsqueda ya mira en las dos listas, no hace falta cambiar mientras se escribe.

### 7. Verificación: modo de línea de órdenes del mismo binario

`mascota --verificar` no abre ventanas: carga el diccionario con el mismo parser, ejecuta `nvim --headless` con un script Lua que vuelca los mapeos globales (`nvim_get_keymap` para los modos normal, visual e inserción: `lhs`, `desc`, y el archivo de origen) en JSON, y compara.

- Los mapeos con carga diferida de lazy.nvim (`keys = {...}`) aparecen en el volcado porque lazy registra un mapeo provisional con su `desc`.
- Los mapeos locales de buffer (los de LSP: `gd`, `K`, `<leader>ca`…) no existen sin un servidor adjunto. Esas entradas se dejan con `mapeo = false` y quedan fuera, igual que el Vim incorporado. Es una limitación aceptada.
- Lo mismo pasa con los de gitsigns (`]h`, `<leader>gh…`, solo en archivos de un repositorio), los de un lenguaje (`<leader>cM` en TypeScript, `<leader>cv` en Python), los del autocompletado y las teclas de dentro del buscador, del explorador o de las listas de GitHub, que define el plugin y no son mapeos de Neovim. Van sin `nvim`. Ampliación del 2026-11-26: el inventario salió de un volcado de todos los mapeos globales (modos n, x, o, i, t) y de leer las specs de LazyVim de esos plugins.
- "Cambió de función" se detecta comparando `desc` del diccionario con la de Neovim. Si la entrada no tiene `desc`, el verificador solo comprueba que las teclas existen y muestra la descripción actual para que el usuario la registre.
- "Faltantes" se limita a mapeos cuyo origen esté bajo la carpeta de configuración de Neovim, que se obtiene del propio Neovim (`stdpath('config')`) para que funcione igual en Windows. Neovim solo guarda el origen de los mapeos hechos desde Lua cuando arranca con `-V1`; el script se lanza así.
- `<leader>` se normaliza leyendo `mapleader` del propio Neovim, para comparar `<leader>e` con el `lhs` real.

*Alternativa — analizar los `.lua` como texto:* no ve los mapeos por defecto de LazyVim ni los de los extras, que son justo donde apareció el desfase.

### 8. Motor de frases

Módulo puro que recibe eventos (`inicio-jornada`, `franja`, `sin-pausa`, `sin-resultado`, `clic`) con la hora actual y el estado (última frase espontánea, silencio hasta) y decide si habla y qué frase. Así el espaciado de 20 minutos y el silencio se prueban con un reloj falso.

- **Sin pausa**: Rust consulta cada 30 s los segundos desde el último evento de entrada (`CGEventSourceSecondsSinceLastEventType` en macOS, `GetLastInputInfo` en Windows; ninguno requiere permisos ni da acceso a qué se tecleó). Una inactividad de 5 minutos o más reinicia el contador; al llegar a 90 minutos de actividad emite el evento y reinicia.
- **Franjas**: mediodía (13:00) y final de la tarde (18:00), una vez por día; se guarda la fecha del último disparo en el estado. Saltan dentro de esa hora (13:00–13:59, 18:00–18:59) y solo si hay actividad reciente, para no hablarle a una silla vacía ni soltar la frase del mediodía a media tarde.
- **Reparto**: Rust emite los disparadores que dependen del reloj y de la actividad (paso cada 30 s, lógica pura en `nucleo/jornada.rs`); el motor de frases de la interfaz decide si se habla.
- **Silencio**: `silencio_hasta` (instante) en `estado.json`; "hasta mañana" es las 06:00 del día siguiente. Silenciada, tampoco responde con frases a acciones directas.

### 9. Sprite del perro

Hoja de sprites PNG original, dibujada para este proyecto, con cuadros de 32×32 px escalados ×3 con `image-rendering: pixelated`. Estados: reposo (respira/parpadea), hablando, contento (búsqueda con resultados) y dormido (silenciada). La animación avanza con un temporizador que cambia de cuadro (en reposo, dos veces por segundo), no con una animación CSS `steps()` como se previó: con CSS el motor web redibujaba en cada fotograma y la app gastaba ~1,5 % de un núcleo en reposo. La hoja se genera con un script del repositorio a partir de una definición en texto de los píxeles, para poder retocarla sin editor gráfico.

### 10. Capas desacopladas

Cuatro capas con dependencias en un solo sentido (tema → interfaz → núcleo; plataforma → núcleo):

| Capa | Dónde | Qué contiene | Qué no puede hacer |
|---|---|---|---|
| **Núcleo** | `src/nucleo/` (TS) y `src-tauri/src/nucleo/` (Rust) | Búsqueda, motor de frases, modelo y validación del diccionario, comparación del verificador | Importar Tauri, tocar el DOM, leer archivos o el reloj directamente (todo le llega por parámetros) |
| **Plataforma** | `src-tauri/src/plataforma/{mod,macos,windows}.rs` | Un `trait` con: preparar la ventana, abrir/cerrar la caja con su foco, segundos de inactividad, carpeta de configuración | Contener reglas de negocio |
| **Interfaz** | `src/interfaz/` | Vistas (mascota, bocadillo, caja) que pintan el estado del núcleo y emiten intenciones; estructura HTML con nombres de clase estables | Decidir qué coincide o cuándo se habla; contener colores, medidas o imágenes |
| **Tema** | `src/temas/perro/` | `tema.css` (variables de color, tipografía, medidas, formas), la hoja de sprites y `tema.json` (tamaño de cuadro y cuadros por estado) | Contener lógica |

- El tema activo se elige en un único punto (`src/temas/activo.ts`). Cambiar de personaje o de estilo es añadir una carpeta en `src/temas/` y cambiar esa línea.
- El contrato del tema es explícito: los cuatro estados (reposo, hablando, contento, dormido) y la lista de variables CSS que la interfaz usa. Una prueba valida cada tema contra ese contrato.
- Los iconos de la app y de la bandeja también salen del tema: un script los genera en `src-tauri/icons/` a partir del tema activo, para que cambiar de personaje no deje el icono antiguo.
- Los textos de la interfaz ("Sin resultados", opciones del menú) viven en un único archivo de textos, no repartidos por las vistas.
- El puente entre web y Rust es un módulo único y tipado (`src/puente.ts`): las vistas no llaman a Tauri directamente, así que la interfaz se puede abrir en un navegador con un puente simulado para trabajar el diseño.

*Alternativa — temas cargados en tiempo de ejecución desde la carpeta de configuración:* daría temas sin recompilar, pero obligaría a que el webview cargue archivos arbitrarios del disco, lo que choca con la decisión 12. Los temas van dentro del paquete.

- **Una sola instancia**: al arrancar, la app toma un cerrojo del sistema sobre `mascota.lock` en su carpeta de configuración (`File::try_lock`, igual en macOS y en Windows). Si ya lo tiene otro proceso, termina sin hacer nada. El sistema libera el cerrojo cuando el proceso muere, así que un cierre inesperado no lo deja atascado. Se eligió frente al plugin de instancia única de Tauri para no añadir un plugin ni un canal entre procesos. `--verificar` no toma el cerrojo: puede ejecutarse con la mascota abierta.

### 11. Windows

- Todo lo específico del sistema está en la capa de plataforma; fuera de ella no hay `#[cfg(target_os)]`.
- Icono y menú: la bandeja de Tauri cubre la barra de menús de macOS y la bandeja de Windows con el mismo código.
- Instalador: NSIS por usuario (sin privilegios de administrador), generado por `tauri build` en Windows. Usa el WebView2 ya presente en Windows 10/11; el instalador no descarga nada (modo de WebView2 sin descarga). Corrección del 2026-12-02: ese modo no comprueba nada, así que es la app quien lo hace al arrancar; si WebView2 falta, muestra un aviso con qué instalar y termina, en lugar de abortar sin decir nada (Tauri aborta si no puede crear la ventana, y en Windows la app no tiene consola). Lo mismo para cualquier otro fallo de arranque. Sin ejecutar en Windows, como el resto (tarea 9.4).
- Compilación: un flujo de GitHub Actions con matriz `macos-latest` / `windows-latest` que ejecuta las pruebas y deja los instaladores como artefactos. Se entrega el archivo del flujo; ejecutarlo requiere que el usuario suba el proyecto a un repositorio. Alternativa equivalente: `pnpm tauri build` en un equipo con Windows.
- El atajo Ctrl + Shift + Espacio es el mismo en ambos sistemas.

### 12. Seguridad: superficie mínima

- **Permisos de Tauri (capabilities)**: el webview no recibe ningún permiso de sistema de archivos, shell, HTTP, diálogo ni portapapeles. Solo se habilitan las órdenes propias de la app y los eventos. No se instalan los plugins `fs`, `shell`, `http` ni `updater`.
- **Capability mínima**: una sola, asignada solo a la ventana principal y solo a contenido local del paquete (sin orígenes remotos). No se usa el conjunto por defecto `core:default`: se listan uno a uno los permisos necesarios (eventos y, si hace falta, arrastrar la ventana). `withGlobalTauri` desactivado y sin herramientas de desarrollo en la compilación final.
- **Órdenes propias, cerradas**: `obtener_diccionario`, `obtener_frases`, `obtener_estado`, `cerrar_caja`, `registrar_sin_resultado(consulta)` y `ajustar_ventana(ancho, alto, mascota_ancho, mascota_alto)`. Ninguna acepta rutas, órdenes ni URL. `consulta` se limita a 200 caracteres y se escribe en una sola línea (se eliminan saltos de línea y caracteres de control); los tamaños se acotan a la pantalla. La lista está declarada en `build.rs`, de modo que una orden que no esté en ella y en la capability no se puede invocar. No hay orden para guardar la posición: el arrastre usa el permiso `core:window:allow-start-dragging` y es Rust quien observa dónde quedó la ventana. Un único hilo espera a que la mascota lleve 700 ms quieta y entonces guarda (antes se lanzaba un hilo por cada aviso de movimiento).
- **CSP estricta**: `default-src 'none'`; scripts, estilos e imágenes solo desde el propio paquete; sin `unsafe-inline` ni `unsafe-eval`; `connect-src` solo el canal interno de Tauri. Sin recursos remotos: la tipografía es del sistema o va empaquetada.
- **Navegación bloqueada**: el webview no puede navegar a otra URL ni abrir ventanas nuevas.
- **Pintado como texto**: las vistas usan `textContent`; `innerHTML` queda prohibido por una regla de lint. El lint es un script propio (`scripts/lint.mjs`) en lugar de ESLint, para no añadir dependencias: además de eso prohíbe el almacenamiento del navegador, ejecutar código a partir de texto, usar la red y que otro archivo que no sea `src/puente.ts` importe Tauri.
- **Archivos**: toda E/S está en Rust y pasa por el módulo que resuelve la carpeta de configuración. Límite de 1 MB por archivo de entrada. El registro de búsquedas sin resultado se trunca al superar 1 MB.
- **Datos del motor web**: WebKit (macOS) y WebView2 (Windows) crean por su cuenta una carpeta de caché propia de la app fuera de la carpeta de configuración (`~/Library/WebKit/<id>` y `~/Library/Caches/<id>`; `%LOCALAPPDATA%\<id>`). No se puede evitar. La app no guarda nada ahí: la interfaz no usa `localStorage`, `sessionStorage`, cookies ni IndexedDB (regla de lint); todo el estado va por Rust a `estado.json`.
- **Valores leídos de `estado.json`**: se validan como cualquier entrada externa (atajo con formato reconocido, posición dentro de la pantalla, fecha de silencio válida); si no validan se usan los valores por defecto.
- **Procesos**: la app con ventana solo abre `atajos.toml` y, desde el 2026-12-12, `shell.toml`, con el editor por defecto (ruta fija, desde Rust, desde el menú). El modo `--verificar` lanza `nvim` con argumentos fijos y sin intérprete de órdenes; el script Lua va embebido en el binario y se pasa por argumento, no se lee de una ruta modificable.
- **macOS**: sin *entitlements* adicionales; no se piden permisos de accesibilidad ni de monitorización de entrada (el atajo global registrado por el sistema no los necesita).
- **Paquete de macOS para otros equipos** (2026-12-02): firma ad hoc de todo el paquete (`signingIdentity: "-"`); sin ella solo quedaba firmado el binario y `codesign --verify` fallaba, con lo que otro Mac daría la app por dañada. Versión mínima declarada: macOS 12 (la interfaz se compila para Safari 15; antes se declaraba 10.13). El CI y `pnpm empaquetar:mac` generan un binario universal (Apple Silicon e Intel). `pnpm empaquetar:mac` además sustituye las rutas de la carpeta de usuario que el compilador deja en el binario (`--remap-path-prefix`; la opción `trim-paths` de Cargo aún no es estable en 1.100).
- **Permisos de los archivos**: en macOS el proceso con ventana arranca con máscara 077, de modo que su carpeta y sus archivos nacen sin acceso para otros usuarios (el registro de búsquedas es privado). Es un ajuste del proceso en la capa de plataforma, no un acceso a disco, y se aplica después de `--verificar` para que Neovim no lo herede. No cambia los permisos de lo que ya existía.
- **Navegación**: el origen propio se acepta solo sin puerto (`tauri.localhost:8080` sería un servidor cualquiera del equipo).
- **Windows, Bloc de notas de reserva**: se abre por su ruta completa en la carpeta del sistema, no por nombre.
- **Cadena de suministro**: versiones exactas y archivos de bloqueo (`Cargo.lock`, `pnpm-lock.yaml`) versionados; `cargo audit` y `pnpm audit` en las pruebas y en CI; el mínimo de dependencias (sin framework de interfaz). En el flujo de CI, las acciones se fijan por SHA de commit, con `permissions: contents: read` y sin secretos.

Límite honesto: ejecutar la verificación carga la configuración de Neovim del usuario, que es código suyo y de sus plugins; es lo mismo que ocurre al abrir Neovim, y por eso solo se hace a petición.

### 13. Pruebas

- Web: Vitest para `buscar` (los escenarios de la spec son los casos) y para el motor de frases.
- Rust: `cargo test` para el parser/validador del diccionario, la comparación del verificador (con un volcado de Neovim de ejemplo, sin ejecutar `nvim`) y una prueba que carga el diccionario inicial embebido y comprueba tamaño y cobertura de la chuleta.
- Contrato de temas, ausencia de `innerHTML` y forma de las *capabilities* se comprueban con pruebas automáticas.
- Foco, transparencia y menú se comprueban a mano en la app real, en macOS y en Windows; cada tarea indica qué observar.

## Risks / Trade-offs

- **El panel no activador no recibe teclado en el webview** → se detecta en la primera tarea; plan de reserva: alternativa A de la decisión 2.
- **El foco en Windows no vuelve a la terminal en algún caso** (Windows restringe quién puede tomar el primer plano) → se prueba en la tarea de Windows con Windows Terminal; reserva: minimizar/ocultar la ventana propia para que el sistema reactive la anterior.
- **No hay equipo con Windows disponible para las comprobaciones manuales** → el código de Windows se compila y pasa pruebas en CI, pero el foco y la bandeja quedan sin verificar hasta que el usuario los pruebe; se indicará así, sin darlo por verificado.
- **Instaladores sin firmar** → aviso de SmartScreen/Gatekeeper en la primera ejecución; se documenta cómo abrirlos. Firmar exige certificados de pago y queda fuera.
- **Una dependencia con una vulnerabilidad futura** → auditorías en CI y pocas dependencias; sin red ni permisos, el impacto posible es reducido.
- **`tauri-nspanel` es un plugin de la comunidad y depende de la versión de Tauri** → fijar versión exacta; el uso se aísla en un módulo de Rust para poder sustituirlo por llamadas directas a AppKit.
- **Ctrl + Shift + Espacio ya lo usa otra app** → si el registro del atajo falla, la app lo indica en el menú de la barra; el atajo se lee de `estado.json` para poder cambiarlo sin recompilar. Comprobado al implementar: macOS no rechaza un atajo que ya tiene otra app (ambas lo reciben), así que el aviso solo puede aparecer en Windows.
- **El consumo de memoria es mayor que el estimado al elegir Tauri** (~30–50 MB) → la medición real está en el README. El proceso propio es pequeño; el grueso es el motor web del sistema, que corre en procesos aparte.
- **El webview transparente consume más de lo previsto en reposo** → medir memoria y CPU en reposo en la verificación final; la animación de reposo es de pocos cuadros y se pausa cuando la mascota está oculta.
- **El origen de los mapeos con `-V1` no es fiable para todos los casos** → si un mapeo no trae origen, no se cuenta como faltante (se prefiere no avisar a avisar en falso); la tarea del script lo comprueba contra la config real.
- **El contenido del diccionario es trabajo editorial y puede tener errores** → el verificador se ejecuta contra la config real antes de dar el diccionario inicial por terminado.
- **Las entradas de LSP no se verifican** → limitación documentada en el README.

## Open Questions

- Las frases concretas y el nombre del perro: se redactan durante la implementación y el usuario las cambia en `frases.toml`.
- Posición inicial exacta de la mascota (se propone esquina inferior derecha de la pantalla principal).
