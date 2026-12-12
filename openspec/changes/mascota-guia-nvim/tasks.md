# Tasks

## 1. Prototipo del foco (riesgo técnico)

- [x] 1.1 Crear el proyecto Tauri 2 en la raíz (pnpm, TypeScript sin framework, versiones exactas) con la estructura de capas del diseño (`src/nucleo`, `src/interfaz`, `src/temas/perro`, `src/puente.ts`, `src-tauri/src/nucleo`, `src-tauri/src/plataforma`) y verificar que `pnpm tauri dev` abre una ventana
- [x] 1.2 Configurar la ventana sin marco, transparente, siempre encima y visible en todos los escritorios, y la app como *Accessory*; verificar que no aparece en el Dock ni en Cmd+Tab y que se ve lo que hay detrás
- [x] 1.3 Definir el `trait` de plataforma (preparar ventana, abrir/cerrar caja, inactividad, carpeta de configuración) e implementar en `plataforma/macos.rs` el panel no activador y registrar Ctrl + Shift + Espacio para mostrar/ocultar un campo de texto con el cursor dentro; verificar a mano que, desde Neovim en la terminal, el atajo abre la caja y se puede escribir sin clic
- [x] 1.4 Cerrar con `Esc` vaciando el campo; verificar a mano en la terminal y en otra app que la siguiente tecla tras `Esc` la recibe la ventana que tenía el foco, y que hacer clic en la ventana en reposo no quita el foco a la terminal
- [x] 1.5 Si 1.3 o 1.4 fallan, aplicar la alternativa A de la decisión 2 del diseño y repetir las mismas comprobaciones; anotar en `design.md` la técnica que quedó — no hizo falta: 1.3 y 1.4 pasaron con el panel no activador (comprobado a mano el 2026-11-26)

## 2. Base de seguridad

- [x] 2.1 Configurar las *capabilities* de Tauri solo con órdenes propias y eventos, sin plugins `fs`, `shell`, `http` ni `updater`, con una sola capability limitada a la ventana principal y a contenido local, permisos listados uno a uno (sin `core:default`), `withGlobalTauri` desactivado y sin herramientas de desarrollo en la compilación final; verificar con una prueba que lee la configuración y falla si aparece algún permiso de esos, `core:default`, un origen remoto o `withGlobalTauri`
- [x] 2.2 Establecer la CSP estricta (sin orígenes externos, sin `unsafe-inline` ni `unsafe-eval`) y bloquear navegación y ventanas nuevas; verificar en la app que la interfaz carga sin errores de CSP y que un intento de navegar a una URL externa no hace nada
- [x] 2.3 Añadir las reglas de lint que prohíben `innerHTML` y similares y el almacenamiento del navegador (`localStorage`, `sessionStorage`, `document.cookie`, `indexedDB`), y `cargo audit` + `pnpm audit` al comando de pruebas; verificar que el lint falla ante un `innerHTML` y un `localStorage` de ejemplo y que ambas auditorías pasan
- [x] 2.4 Implementar el módulo único que resuelve la carpeta de configuración y por el que pasa toda la E/S, con el límite de 1 MB por archivo; verificar con `cargo test` que rechaza un archivo mayor y que ninguna función acepta rutas externas

## 3. Diccionario: formato, carga y errores

- [x] 3.1 Implementar en Rust el modelo y el parser/validador de `atajos.toml` (grupo, teclas y acción obligatorios; claves, propio, mapeo, nvim y desc opcionales) con errores que indiquen línea o entrada; verificar con `cargo test` los casos válido, entrada mínima, sintaxis rota y campo obligatorio ausente
- [x] 3.2 Crear `~/.config/mascota/atajos.toml` desde el diccionario embebido solo si no existe; verificar con una prueba sobre un directorio temporal que se crea en el primer arranque y que uno existente no se toca
- [x] 3.3 Vigilar el archivo y recargar, conservando la última versión válida y el mensaje de error cuando la nueva no valida; verificar con pruebas que una edición válida sustituye el contenido y una inválida lo conserva y expone el error
- [x] 3.4 Exponer al lado web, a través de `src/puente.ts`, el diccionario y el error vigente (orden al cargar y evento al cambiar); verificar en la app que editar y guardar el archivo cambia lo que recibe la interfaz sin reiniciar

## 4. Buscador

- [x] 4.1 Implementar la función pura de búsqueda (normalización de tildes y mayúsculas, todas las palabras, vistas de grupos/resultados/vacío, orden directo antes que por grupo) con pruebas Vitest que cubran cada escenario de "Filtrar mientras se escribe", "Presentación de los resultados" y "Lista de grupos"; verificar que `pnpm test` pasa
- [x] 4.2 Construir la caja en `src/interfaz` usando solo variables del tema y `textContent`: resultados con teclas, acción, grupo y marca ★, actualizados en cada pulsación; verificar en la app que escribir filtra sin pulsar `Enter` y que una entrada con `<img src=x onerror=alert(1)>` se muestra como texto
- [x] 4.3 Añadir la lista de grupos con contador para caja vacía y `comandos`, selección con flechas, `Enter` y clic, y vuelta a los grupos al vaciar la caja; verificar a mano los tres escenarios de "Lista de grupos"
- [x] 4.4 Mostrar el aviso de "sin resultados" y el aviso de error del diccionario con su ubicación; verificar rompiendo el archivo a propósito que la caja lo indica y sigue buscando con el contenido anterior
- [x] 4.5 Registrar en `sin-resultado.log` de la carpeta de configuración (fecha y consulta, máximo 200 caracteres, una sola línea, truncado del archivo a 1 MB) al cerrar o pulsar `Enter` sin resultados; verificar con pruebas de Rust el formato, el saneado de saltos de línea y el truncado, y a mano que una búsqueda con resultados no añade nada
- [x] 4.6 Ajustar el tamaño de la ventana al contenido visible al abrir y cerrar la caja; verificar que con la caja cerrada se puede hacer clic en lo que queda alrededor del perro

## 5. Contenido del diccionario inicial

- [x] 5.1 Escribir las entradas de la chuleta (grupos de `CLAUDE.md`, ★ como `propio`, `<leader> ac`/`aa`/`ad` de Claude Code corregidos) con sus claves en español y `mapeo`/`nvim` donde corresponda; verificar con una prueba que cada atajo de la chuleta tiene entrada y que los ★ están marcados
- [x] 5.2 Escribir las entradas de Vim esencial (moverse entre líneas, moverse por el texto, modos, copiar/pegar, buscar/reemplazar, deshacer/rehacer) con claves; verificar con una prueba que el total queda entre 120 y 150 y que `ocultar barra`, `navegación entre líneas` y `claude` devuelven los resultados que piden las specs

## 6. Verificador contra Neovim

- [x] 6.1 Escribir el script Lua, embebido en el binario, que vuelca en JSON los mapeos globales (modos n, v, i) con `lhs`, `desc`, origen, `mapleader` y `stdpath('config')`, lanzado con `nvim --headless -V1` con argumentos fijos y sin intérprete de órdenes; verificar ejecutándolo contra la config real que incluye `<leader>e`, `<leader>ac`, y `ss` con origen en `keymaps.lua`
- [x] 6.2 Implementar la comparación como función pura (desaparecidos, cambiados de función, faltantes propios; ignora entradas sin `mapeo`; no cuenta como faltante un mapeo sin origen); verificar con `cargo test` sobre un volcado de ejemplo los escenarios de "Verificación contra la configuración de Neovim"
- [x] 6.3 Añadir el modo `--verificar` al binario (sin ventanas, informe legible, código 0 sin hallazgos y distinto de 0 con hallazgos o si `nvim` no está o falla); verificar ejecutándolo con el diccionario inicial y con un `PATH` sin `nvim`
- [x] 6.4 Ejecutar la verificación contra la config real y corregir el diccionario inicial hasta que no haya hallazgos, registrando `desc` en las entradas con mapeo; verificar que el comando termina con código 0

## 7. Mascota y frases

- [x] 7.1 Definir el contrato de tema (estados requeridos y variables CSS) y crear `src/temas/perro/` con `tema.css`, `tema.json` y la hoja de sprites original del perro (32×32; reposo, hablando, contento, dormido) generada por un script desde una definición en texto, y generar con otro script los iconos de la app y de la bandeja a partir del tema activo; verificar que una prueba valida el tema contra el contrato y falla si se le quita un estado
- [x] 7.2 Añadir un segundo tema mínimo de prueba (otro personaje con formas simples) y verificar que cambiar la línea de `src/temas/activo.ts` cambia todo el aspecto sin tocar ningún otro archivo; dejarlo como ejemplo documentado
- [x] 7.3 Mostrar el perro animado con CSS `steps()` y cambio de estado, con una reacción al clic; verificar en la app la animación de reposo y que el clic no quita el foco a la terminal
- [x] 7.4 Permitir arrastrar la mascota y guardar la posición en `estado.json`; verificar que tras reiniciar aparece donde se dejó
- [x] 7.5 Implementar el motor de frases puro (eventos, elección sin repetir la última, intervalo de 20 min solo para espontáneas, descarte sin acumular, silencio) con pruebas Vitest de reloj falso para los escenarios de "Frases reactivas" y "Frases espaciadas"; verificar que `pnpm test` pasa
- [x] 7.6 Crear y leer `frases.toml` de la carpeta de configuración, agrupado por disparador, con las frases iniciales en español y vuelta a las iniciales si el archivo no es válido; verificar con `cargo test` ambos casos
- [x] 7.7 Emitir desde Rust los eventos de inicio de jornada, franjas (13:00 y 18:00, una vez al día) y 90 minutos de actividad sin pausa de 5 minutos, usando el tiempo de inactividad que da la capa de plataforma; verificar con pruebas de la lógica de contador con tiempos inyectados
- [x] 7.8 Mostrar el bocadillo, que se retira solo en menos de 10 s, y conectar "sin resultado" y "contento" con el buscador; verificar a mano que el bocadillo aparece y desaparece mientras se escribe en la terminal sin perder el foco

## 8. Menú del sistema

- [x] 8.1 Añadir el icono y el menú con silenciar 1 hora, silenciar hasta mañana, reactivar (solo si está silenciada), ocultar/mostrar mascota, abrir diccionario y salir; verificar a mano que cada opción aparece cuando corresponde
- [x] 8.2 Persistir `silencio_hasta` en `estado.json` y aplicarlo al motor de frases, con el perro en estado dormido; verificar que silenciada no habla ni tras reiniciar, que la búsqueda sigue funcionando y que "Reactivar" la despierta
- [x] 8.3 Implementar ocultar/mostrar (el atajo global sigue abriendo la caja), abrir `atajos.toml` en el editor por defecto y salir; verificar a mano los escenarios correspondientes de "Menú en la barra de macOS"
- [x] 8.4 Indicar en el menú cuando el atajo global no se pudo registrar y leer el atajo de `estado.json`, validando todos sus valores y usando los de por defecto si no son válidos; verificar cambiando el atajo en el archivo y reiniciando, y con una prueba que un `estado.json` corrupto no impide arrancar

## 9. Windows

- [x] 9.1 Implementar `plataforma/windows.rs` (estilos `WS_EX_NOACTIVATE`/`WS_EX_TOOLWINDOW`, guardar y restaurar la ventana en primer plano, `GetLastInputInfo`, carpeta en `%APPDATA%\mascota`); verificar que `cargo check --target x86_64-pc-windows-msvc` compila y que fuera de `plataforma/` no hay ningún `cfg(target_os)`
- [x] 9.2 Configurar el instalador NSIS por usuario, sin privilegios de administrador y sin descarga de WebView2; verificar en la configuración del paquete que ambas opciones están fijadas
- [x] 9.3 Añadir el flujo de GitHub Actions con matriz macOS/Windows que ejecuta lint, pruebas y auditorías y publica los instaladores como artefactos, con las acciones fijadas por SHA, `permissions: contents: read` y sin secretos; verificar la sintaxis del flujo con `actionlint` (o, si el usuario sube el repositorio, que la ejecución termina en verde en ambos sistemas)
- [ ] 9.4 En un equipo o máquina virtual con Windows, instalar y recorrer: atajo desde Windows Terminal, búsqueda, `Esc` y foco de vuelta, clic sobre el perro sin perder el foco, bandeja con todas sus opciones, ausencia en la barra de tareas; si no hay Windows disponible, dejar esta tarea sin marcar y decirlo explícitamente al usuario

## 10. Integración

- [x] 10.1 Escribir `README.md` (instalar en macOS y Windows y cómo abrir un instalador sin firmar, ejecutar, formato de `atajos.toml` y `frases.toml`, uso de `--verificar` y su limitación con los mapeos de LSP, cómo crear o cambiar un tema, y qué accesos tiene y no tiene la app) y actualizar `CLAUDE.md` con el estado real; verificar que los comandos documentados funcionan tal como están escritos
- [x] 10.2 Compilar con `pnpm tauri build`, abrir la app compilada y recorrer de principio a fin: atajo, `ocultar barra`, `comandos` → grupo, `Esc` y foco en Neovim, búsqueda sin resultado registrada, edición del diccionario reflejada, silencio y salir
- [x] 10.3 Medir memoria y CPU de la app compilada tras 10 minutos en reposo y anotar el resultado en el README; verificar que la CPU en reposo es cercana a cero
- [x] 10.4 Revisión de seguridad sobre la app compilada en macOS: sin conexiones de red durante una sesión de uso (por ejemplo con `nettop` o `lsof -i` sobre el proceso), sin diálogos de permisos en el primer arranque, y sin archivos del usuario tocados fuera de la carpeta de configuración, aparte de la caché propia del motor web (`fs_usage` filtrado por el proceso); verificar además que `cargo audit` y `pnpm audit` no informan vulnerabilidades y anotar el resultado en el README

## 11. Ampliación: atajos de los plugins instalados

- [x] 11.1 Inventariar los plugins de la config de Neovim (LazyVim, extras importados en `lua/config/lazy.lua` y `lua/plugins/*.lua`) y volcar todos sus mapeos globales con su `desc`; leer en las specs de LazyVim los locales de buffer (gitsigns, LSP, TypeScript, Python) y en Snacks las teclas del buscador, del explorador y de las listas de GitHub
- [x] 11.2 Añadir las entradas que faltan, en grupos nuevos (Dentro del buscador, Dentro del explorador, Barra de pestañas y de estado, TypeScript y Python, Git y GitHub, Dentro de las listas de GitHub, Buscar dentro de Neovim, Interfaz, Sesiones, Plugins y herramientas) y partiendo «Tareas, Git e IA»; las globales con `nvim` y la `desc` real, las locales sin `nvim`; verificar que el diccionario queda entre 250 y 300 entradas (sustituye el rango de 5.2) y que `github` y `barra de estado` devuelven lo que pide la spec
- [x] 11.3 Ejecutar `--verificar` sobre el diccionario nuevo y las pruebas; verificar que termina con código 0 y que `pnpm test:local` pasa

## 12. Revisión para instalar en otros equipos (2026-12-02)

- [x] 12.1 Subir `url` a 2.5.9 y `cookie` a 0.18.3 (avisos RUSTSEC-2026-0592 y RUSTSEC-2026-0594, publicados después de la última compilación); verificar que `pnpm auditar` vuelve a pasar
- [x] 12.2 Firmar el paquete de macOS ad hoc, declarar macOS 12 como versión mínima y generar un binario universal en CI y con `pnpm empaquetar:mac`, que además quita del binario las rutas de la carpeta de usuario; verificar con `codesign --verify --deep --strict`, `lipo -archs`, `Info.plist`, las cadenas del binario y arrancando las dos arquitecturas (la de Intel con Rosetta)
- [x] 12.3 Avisar con un mensaje, en vez de abortar sin decir nada, cuando falta WebView2 o falla el arranque; abrir el Bloc de notas de reserva por su ruta completa; verificar que `cargo check --target x86_64-pc-windows-msvc` compila (ejecutarlo en Windows queda dentro de 9.4)
- [x] 12.4 Guardar la posición con un único hilo de espera en lugar de uno por aviso de movimiento, aceptar el origen propio solo sin puerto y crear los archivos sin acceso para otros usuarios en macOS; verificar con `pnpm test:local` y con la autoprueba que lo creado queda con permisos 600
- [ ] 12.5 En otro Mac, descargar el paquete universal y comprobar que macOS ofrece «Abrir igualmente» (y no «está dañada»), y arrastrar la mascota y reiniciar para ver que la posición se guarda; necesita a una persona

## 13. Lista de comandos del shell y menú de listas (2026-12-12)

- [x] 13.1 Añadir `shell.toml` a la lista cerrada de archivos y generalizar `almacen.rs` a varias listas (nombre, archivo y contenido inicial), cada una con su recarga y su error; verificar con pruebas sobre un directorio temporal que se crea si falta y que un error en una lista no afecta a la otra
- [x] 13.2 Escribir la lista inicial del shell (131 comandos en 14 grupos, con claves) en `src-tauri/recursos/shell.toml`; verificar con pruebas que es válida, que no repite comandos y que los sinónimos de ejemplo (`renombrar`, `permission denied`, `mi ip`) encuentran su comando
- [x] 13.3 Hacer que `buscar` y `verGrupo` reciban la lista activa: grupos de la activa y búsqueda en todas, con la activa primero; verificar con los escenarios de «Menú de listas» como pruebas de Vitest
- [x] 13.4 Pintar el menú encima del campo, cambiar de lista con ← → (caja vacía o viendo un grupo) y con clic sin quitar el foco al campo, e indicar la lista de cada resultado; verificar con la autoprueba en la app real (paso 2b) y a la vista en el navegador con el puente simulado
- [x] 13.5 Actualizar el README, `CLAUDE.md` y las specs
- [x] 13.6 Añadir al menú del sistema «Abrir comandos del shell», que abre `shell.toml` igual que «Abrir diccionario» abre `atajos.toml` (ampliación de la excepción de procesos, autorizada por el usuario); usa la misma función de plataforma, sin código nuevo por sistema. Verificado que compila y que `pnpm test:local` pasa; falta elegir la opción a mano en la app y ver que se abre el archivo
- [ ] 13.7 Usar el menú y la lista del shell en la app compilada durante una sesión de trabajo real y anotar en `sin-resultado.log` lo que no se encuentre; necesita a una persona
