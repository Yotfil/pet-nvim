# Proposal

## Why

Para recordar un atajo de Neovim, hoy el usuario le pregunta a Claude y la respuesta tarda; su chuleta en papel no se puede buscar, no cubre el Vim básico y ya tiene un desfase confirmado (`<leader>aa` figura como Copilot Chat y hoy es "aceptar diff" de Claude Code). Hace falta una consulta local, instantánea y con sus propias palabras, que además acompañe durante la jornada.

## What Changes

Proyecto nuevo: no hay código previo. Se introduce una app de escritorio para macOS y Windows (Tauri) con:

- Una **mascota** (un perro en pixel art) en una ventana transparente, siempre encima, que en reposo no roba el foco.
- Un **atajo global, Ctrl + Shift + Espacio**, que abre una caja de búsqueda junto a la mascota; filtra mientras se escribe y `Esc` la cierra devolviendo el foco a la app anterior (la terminal).
- **Búsqueda por palabras clave** sin red, que ignora tildes y mayúsculas y compara contra acción, grupo, teclas y sinónimos. `comandos` (o la caja vacía) muestra la lista de grupos; al elegir uno se ven sus atajos.
- Un **diccionario local en un archivo de texto** editable a mano, con ~290 entradas: la chuleta del usuario (LazyVim + atajos propios ★), el Vim esencial (movimientos, modos, copiar/pegar, buscar/reemplazar, deshacer) y los atajos de los plugins que tiene instalados (Git y GitHub, interfaz, barras, sesiones, buscador, lenguajes, IA, y las teclas de dentro del buscador, del explorador y de las listas de GitHub).
- Un **comando de verificación** que compara el diccionario con la configuración real de Neovim y avisa de atajos que cambiaron, desaparecieron o faltan.
- Un **registro de búsquedas sin resultado**, para saber qué sinónimos añadir.
- **Frases cómicas reactivas y espaciadas** (hora del día, mucho rato sin pausa, búsqueda sin resultado), como mucho una cada 20 minutos.
- Un **menú en el área de iconos del sistema** (barra de menús en macOS, bandeja en Windows) para silenciar (1 h / hasta mañana), ocultar la mascota, abrir el diccionario y salir.
- **Instalable en macOS y en Windows**, con el mismo comportamiento en ambos.
- **Mínimo acceso al equipo**: sin red, sin permisos especiales del sistema, y sin leer ni escribir fuera de su propia carpeta de configuración.
- **Aspecto desacoplado**: el personaje y el estilo visual se pueden sustituir sin tocar la búsqueda, el diccionario ni la lógica de la mascota.

Fuera de alcance: plugin de Neovim, las teclas internas de lazygit (es un programa aparte), Linux, sonido, actualización automática, y cualquier consulta por red o a un modelo de IA.

## Capabilities

### New Capabilities

- `buscador-atajos`: la caja de búsqueda — atajo global, comportamiento del foco, reglas de coincidencia, navegación por grupos y registro de búsquedas sin resultado.
- `diccionario-atajos`: el archivo de diccionario — formato de las entradas, contenido mínimo, recarga al editarlo, manejo de errores y el comando que lo verifica contra la config de Neovim.
- `mascota-compania`: la mascota — presencia en pantalla, frases reactivas y su espaciado, y el menú del sistema para silenciarla u ocultarla.
- `privacidad-seguridad`: los límites de acceso de la app — sin red, archivos solo en su carpeta, sin permisos especiales, y contenido editable tratado siempre como texto.

### Modified Capabilities

Ninguna (no existen specs previas).

## Impact

- **Código nuevo** en la raíz del repositorio: proyecto Tauri 2 (`src-tauri/` en Rust, `src/` con la interfaz web en TypeScript), gestionado con pnpm.
- **Dependencias**: Tauri 2 y su plugin de atajo global; código específico por sistema para el foco (panel no activador en macOS, API de ventanas en Windows); un parser de TOML. Versiones fijadas. Sin servicios externos.
- **Windows**: el instalador se compila en Windows (no desde macOS), mediante un flujo de CI o una máquina Windows; las comprobaciones manuales de foco y bandeja necesitan un equipo o una máquina virtual con Windows.
- **Archivos del usuario**: se crea la carpeta de configuración de la mascota (`~/.config/mascota/` en macOS, `%APPDATA%\mascota\` en Windows) con el diccionario, las frases y el registro de búsquedas sin resultado. La configuración de Neovim (`~/.config/nvim`) solo se lee, nunca se modifica.
- **Sistema**: la app con ventana no ejecuta ningún otro programa; `nvim --headless` solo lo lanza el modo de verificación, que el usuario invoca a mano desde la terminal. No requiere Xcode completo, permisos de accesibilidad ni privilegios de administrador.
