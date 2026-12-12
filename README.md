# Mascota

Una mascota de escritorio (un perro en pixel art) que vive en una esquina de la
pantalla y te dice los atajos de Neovim cuando se los pides. Pulsas
**Ctrl + Shift + Espacio**, escribes un par de palabras («ocultar barra»,
«navegación entre líneas») y responde al instante, sin red. También lleva una
segunda lista con los comandos del shell (`ls`, `grep`, `find`, `curl`…), y la
búsqueda mira en las dos a la vez.

Funciona en macOS y está preparada para Windows (ver [Windows](#windows)).

## Para qué sirve

Neovim tiene cientos de atajos, y cada configuración y cada plugin añaden los
suyos. Cuando no recuerdas uno, lo normal es salir del editor a buscarlo: en
una chuleta, en la documentación o preguntándole a alguien. Mascota quiere que
esa consulta cueste menos que cambiar de ventana:

- **Sin soltar el teclado.** Un atajo global abre la caja de búsqueda, `Esc` la
  cierra y el foco vuelve a la terminal donde estabas.
- **Con tus palabras.** No hace falta recordar el nombre exacto de la acción:
  cada atajo lleva sinónimos, así que «barra lateral» encuentra «explorador de
  archivos». Lo que no encuentres queda anotado para que añadas la palabra.
- **Con tus atajos.** El diccionario es un archivo de texto que editas a mano,
  y la app puede compararlo con tu Neovim real para avisarte de lo que cambió.
- **Local y discreta.** Sin red, sin cuenta, sin telemetría y sin permisos
  especiales del sistema (ver [qué puede y qué no puede hacer](#qué-puede-y-qué-no-puede-hacer-la-app)).

Además hace algo de compañía: de vez en cuando suelta una frase, y te avisa si
llevas mucho rato sin parar.

## Uso

| Haces | Pasa |
|---|---|
| Ctrl + Shift + Espacio | Se abre la caja de búsqueda junto al perro, con el cursor dentro |
| Escribes | Filtra mientras escribes, en las dos listas a la vez; ignora tildes y mayúsculas |
| Caja vacía, o `comandos` | Lista de grupos; ↑ ↓ y Enter (o clic) para ver los atajos de uno |
| ← → con la caja vacía o viendo un grupo (o clic en el menú) | Cambia de lista: **Neovim** o **Shell** |
| Esc, o el atajo otra vez | Se cierra y el teclado vuelve a donde estabas |
| Arrastras el perro | Se queda donde lo sueltes, también tras reiniciar |
| Clic en el perro | Reacciona |
| Icono de la barra de menús | Silenciar 1 hora / hasta mañana, ocultar la mascota, abrir el diccionario o los comandos del shell, salir |

Los atajos marcados con ★ son los propios de quien usa el diccionario (los que
definió en su configuración), para distinguirlos de los que trae Neovim o una
distribución como LazyVim.

El menú de arriba de la caja elige la lista cuyos grupos ves. La búsqueda no
depende de él: siempre recorre las dos listas, pone primero los resultados de
la que está elegida y dice de cuál sale cada uno. Con una búsqueda escrita,
← → mueven el cursor por el texto, como en cualquier campo.

Si buscas algo que no está, queda anotado en `sin-resultado.log`: es la lista
de sinónimos que le faltan al diccionario.

## Descargar e instalar

Hay dos caminos: bajar el instalador ya compilado (lo más rápido) o compilarla
tú desde el código.

### Instalador ya compilado

Versión 0.1.0 (preliminar):

| Sistema | Descarga |
|---|---|
| macOS 12 o posterior, Apple Silicon o Intel | [Mascota_0.1.0_universal.dmg](https://github.com/Yotfil/pet-nvim/releases/download/v0.1.0/Mascota_0.1.0_universal.dmg) |
| Windows 10 u 11, 64 bits | [Mascota_0.1.0_x64-setup.exe](https://github.com/Yotfil/pet-nvim/releases/download/v0.1.0/Mascota_0.1.0_x64-setup.exe) |

- **macOS**: abre el `.dmg` y arrastra Mascota a Aplicaciones.
- **Windows**: ejecuta el instalador. Se instala solo para tu usuario, sin
  permisos de administrador.

Las notas de cada versión, sus sumas SHA-256 y las versiones anteriores están
en la página de [versiones](https://github.com/Yotfil/pet-nvim/releases).

Ninguno de los dos está firmado con un certificado de pago, así que el sistema
avisará la primera vez:

- **macOS**: la app lleva solo una firma local («ad hoc»). Ábrela, ve a
  *Ajustes del Sistema → Privacidad y seguridad* y pulsa «Abrir igualmente», o
  quítale la marca de descarga con
  `xattr -dr com.apple.quarantine /Applications/Mascota.app`.
- **Windows**: SmartScreen → «Más información» → «Ejecutar de todas formas».

En un equipo de empresa, el antivirus o la protección corporativa (CrowdStrike,
Defender for Endpoint y similares) puede bloquear el instalador precisamente
por no estar firmado. No intentes saltártelo: pide permiso a tu equipo de TI,
que puede revisar el código y autorizarlo.

Las versiones publicadas son preliminares: la de Windows compila y pasa sus
pruebas, pero nadie la ha usado todavía en un Windows real (ver
[Windows](#windows)).

Además, cada cambio en `main` se compila en GitHub Actions. Si quieres lo
último sin esperar a una versión, en la pestaña
[Actions](https://github.com/Yotfil/pet-nvim/actions) abre la última ejecución
en verde y descarga `mascota-macOS` o `mascota-Windows` (hace falta haber
iniciado sesión en GitHub; se conservan 14 días).

### Requisitos para compilar

- [Node](https://nodejs.org) 24 y [pnpm](https://pnpm.io) 12.
- [Rust](https://rustup.rs) instalado con `rustup`. La versión exacta la fija
  `rust-toolchain.toml` y se instala sola la primera vez.
- macOS: las Command Line Tools (`xcode-select --install`). No hace falta Xcode.
- Windows: las «Build Tools» de Visual Studio con la carga de C++.

### Compilar en macOS

Necesita macOS 12 o posterior.

```sh
git clone https://github.com/Yotfil/pet-nvim.git
cd pet-nvim
pnpm install
pnpm tauri build --bundles app
cp -R src-tauri/target/release/bundle/macos/Mascota.app /Applications/
open /Applications/Mascota.app
```

La primera compilación tarda unos minutos. Una copia compilada en tu propia
máquina se abre sin avisos del sistema. Al abrirla:

- Aparece el perro en la esquina inferior derecha y un icono en la barra de
  menús. No sale en el Dock ni en Cmd + Tab: se maneja desde ese icono.
- Se crea `~/.config/mascota/` con un diccionario y unas frases de ejemplo
  (ver [Tus archivos](#tus-archivos)).
- Para que arranque al iniciar sesión, añádela en *Ajustes del Sistema →
  General → Ítems de inicio*.

**Para pasarle la app a otra persona**, compila el paquete universal: una sola
app para Apple Silicon e Intel, que además no lleva dentro las rutas de la
carpeta de usuario de quien la compiló (una compilación normal sí las lleva).

```sh
rustup target add x86_64-apple-darwin   # una sola vez
pnpm empaquetar:mac                     # src-tauri/target/universal-apple-darwin/release/bundle/macos/Mascota.app
```

### Windows

En un equipo con Windows:

```sh
git clone https://github.com/Yotfil/pet-nvim.git
cd pet-nvim
pnpm install
pnpm tauri build
```

El instalador queda en `src-tauri\target\release\bundle\nsis\` (no se puede
generar desde macOS). Se instala solo para tu usuario, sin permisos de
administrador, y no descarga nada: usa el WebView2 que ya trae Windows 11 y casi
todos los Windows 10. Si el equipo no lo tiene (algunos Windows 10 antiguos o
de tipo LTSC), la app lo dice al abrirse; instala «Microsoft Edge WebView2
Runtime» desde la web de Microsoft y vuelve a abrirla.

> **Estado en Windows:** el código específico de Windows compila y sus pruebas
> unitarias pasan en el CI, pero nadie ha usado todavía la app en un Windows real.
> El foco al abrir y cerrar la caja y el icono de la bandeja están sin probar.

## Tus archivos

Todo lo que la mascota lee y escribe está en una carpeta:

- macOS: `~/.config/mascota/`
- Windows: `%APPDATA%\mascota\`

| Archivo | Qué es |
|---|---|
| `atajos.toml` | El diccionario de atajos de Neovim (la lista «Neovim»). Lo editas tú |
| `shell.toml` | Los comandos del shell (la lista «Shell»). Lo editas tú |
| `frases.toml` | Las frases de la mascota. Lo editas tú |
| `sin-resultado.log` | Búsquedas que no encontraron nada (fecha y consulta) |
| `estado.json` | Posición, silencio y atajo global |
| `mascota.lock` | Vacío. Marca que la mascota está abierta, para que no se abra dos veces |

Los tres primeros se crean la primera vez con el contenido inicial y **nunca se
sobrescriben**. Puedes borrar cualquiera: se vuelve a crear.

**El diccionario inicial es un ejemplo, no un estándar.** Recoge el Vim
esencial, los atajos de [LazyVim](https://www.lazyvim.org) con sus plugins más
habituales y unos pocos atajos propios del autor (los ★). Sirve tal cual para
el Vim básico y como punto de partida para lo demás: quita lo que no uses,
añade lo tuyo y deja que [`--verificar`](#verificar-el-diccionario-contra-neovim)
te diga qué no coincide con tu Neovim.

### `atajos.toml`

```toml
[[atajo]]
grupo  = "Moverte entre ventanas"                    # obligatorio
teclas = "<leader> e"                                # obligatorio: para leerlas tú
accion = "Abrir o cerrar el explorador de archivos"  # obligatorio
claves = ["barra", "lateral", "ocultar", "árbol"]    # otras palabras con las que lo buscarías
propio = false                                       # true = atajo tuyo (★)
nvim   = ["<leader>e"]                               # las teclas en notación de Neovim
desc   = ["Explorer Snacks (root dir)"]              # descripción de Neovim dada por buena
```

- Solo `grupo`, `teclas` y `accion` son obligatorios.
- Una búsqueda encuentra la entrada si **todas** las palabras escritas aparecen
  en la acción, las claves, las teclas o el grupo. Si no encuentras algo como
  lo buscarías, añade esa palabra a `claves`.
- El orden de los grupos y de los atajos en pantalla es el del archivo.
- `nvim` marca la entrada como mapeo de tu configuración: es lo que comprueba
  `--verificar`. Lleva una tecla por mapeo (`"Ctrl + j / Ctrl + k"` →
  `["<C-j>", "<C-k>"]`) y `desc`, si la pones, una descripción por tecla. Con
  `mapeo = false` la verificación se salta esa entrada.
- Guarda y vuelve a abrir la caja: los cambios se ven sin reiniciar. Si el
  archivo queda con un error, la caja te dice en qué línea está y sigue
  funcionando con la última versión válida. El archivo nunca se toca.
- Máximo 1 MB.

Se abre desde el menú («Abrir diccionario») con tu editor de texto por defecto.

### `shell.toml`

La lista «Shell»: los comandos de la terminal, con el mismo formato que
`atajos.toml`. En `teclas` va el comando tal como se escribe.

```toml
[[atajo]]
grupo  = "Copiar, mover y borrar"
teclas = "mv viejo nuevo"
accion = "Renombrar un archivo o una carpeta"
claves = ["cambiar el nombre", "rename"]
```

La lista inicial trae unos 130 comandos básicos de Linux (casi todos valen
también en macOS): moverse por carpetas, ver y crear archivos, `grep`, `find`, tuberías, permisos, red y
`curl`. Añade tus alias y tus comandos de cada día (con `propio = true` salen
con ★). Se recarga y avisa de los errores igual que `atajos.toml`, y un error
en un archivo no afecta a la otra lista. `--verificar` no la mira: solo
comprueba los atajos de Neovim.

Se abre desde el menú («Abrir comandos del shell») con tu editor de texto por
defecto.

### `frases.toml`

Una lista de frases por disparador: `inicio-jornada`, `mediodia` (sobre las
13:00), `tarde` (sobre las 18:00), `sin-pausa` (90 minutos seguidos sin una
pausa de 5), `sin-resultado` y `clic`.

```toml
sin-pausa = [
  "Llevas hora y media sin parar. Estira las patas.",
  "Mi frase nueva.",
]
```

Los cambios se leen al arrancar. Como mucho dice una frase espontánea cada 20
minutos; las de `sin-resultado` y `clic` responden a algo que haces tú y no
cuentan. Si el archivo no es válido se usan las frases iniciales.

### `estado.json`

Para cambiar el atajo global, edita `"atajo"` con la app cerrada (por ejemplo
`"Alt+Space"` o `"Ctrl+Shift+KeyK"`) y vuelve a abrirla. Si un valor del
archivo no es válido se usa el de por defecto.

## Verificar el diccionario contra Neovim

```sh
/Applications/Mascota.app/Contents/MacOS/mascota --verificar
```

(En Windows: `mascota.exe --verificar` desde la carpeta donde se instaló.)

No abre ninguna ventana ni modifica nada. Ejecuta `nvim --headless`, le pide la
lista de mapeos y la compara con las entradas que tienen `nvim`:

- **Ya no existen**: teclas del diccionario que Neovim ya no tiene mapeadas.
- **Cambiaron de función**: existen, pero su descripción ya no es la de `desc`.
- **Mapeos tuyos sin entrada**: definidos en tu carpeta de configuración de
  Neovim y ausentes del diccionario.

Termina con código 0 si todo está al día, 1 si hay hallazgos y 2 si no pudo
ejecutarse (no hay `nvim`, o tu configuración no carga).

Limitaciones:

- **Los atajos de LSP no se comprueban** (`gd`, `gr`, `K`, `<leader>ca`,
  `<leader>cr`): solo existen cuando hay un servidor de lenguaje conectado a un
  archivo. Están en el diccionario sin `nvim`, igual que el Vim de serie.
- La verificación carga tu configuración de Neovim, que es código tuyo y de tus
  plugins: lo mismo que ocurre al abrir Neovim. Por eso solo se ejecuta cuando
  la pides; la app con ventana no lanza Neovim nunca.

## Qué puede y qué no puede hacer la app

Está pensada para estar abierta toda la jornada sin ser un riesgo.

**No hace:**

- **Red**: ninguna conexión, ni saliente ni entrante. Sin telemetría, sin
  actualizaciones automáticas, sin recursos remotos. Ninguna librería de red
  llega al binario (lo comprueba una prueba).
- **Permisos**: no pide accesibilidad, monitorización de entrada, grabación de
  pantalla, cámara ni micrófono, ni privilegios de administrador.
- **Teclado**: no ve lo que tecleas en otras apps. Solo recibe el atajo global
  (lo registra el sistema) y, para saber si llevas mucho rato sin pausa,
  pregunta al sistema *cuánto hace* de la última pulsación, no cuál fue.
- **Portapapeles y otras ventanas**: no los lee.
- **Otros programas**: la app con ventana no ejecuta ninguno, salvo abrir sus
  propios `atajos.toml` y `shell.toml` con el editor por defecto cuando lo
  pides en el menú.

**Sí hace:**

- Leer y escribir los archivos de su carpeta de configuración. Todo el
  acceso a disco pasa por un único módulo que no acepta rutas. En macOS, lo que
  crea nace sin acceso para otros usuarios del equipo (una carpeta que ya
  existía conserva sus permisos); en Windows, `%APPDATA%` ya es privada.
- El motor web del sistema (WebKit en macOS, WebView2 en Windows) crea su
  propia carpeta de caché para la app (`~/Library/WebKit/app.mascota.escritorio`
  y `~/Library/Caches/app.mascota.escritorio`; `%LOCALAPPDATA%\app.mascota.escritorio`).
  No se puede evitar; la app no guarda nada suyo ahí (no usa almacenamiento del
  navegador ni cookies).
- En `--verificar`, y solo ahí, ejecutar `nvim` con argumentos fijos.

**La interfaz (la parte web) está encerrada:**

- Solo puede pedir seis operaciones a la app, ninguna con rutas, órdenes ni
  direcciones: obtener el diccionario, las frases y el estado, cerrar la caja,
  anotar una búsqueda sin resultado y ajustar el tamaño de la ventana.
- Política de contenido estricta (`default-src 'none'`, sin `unsafe-inline` ni
  `unsafe-eval`), navegación a otras direcciones bloqueada y sin ventanas nuevas.
- El contenido de tus archivos se pinta siempre como texto, nunca como HTML.

Todo esto lo vigilan pruebas automáticas (`src-tauri/tests/seguridad.rs`,
`src-tauri/tests/capas.rs`, `scripts/lint.mjs`): si alguien añade un permiso, un
plugin, un origen o una librería de red, fallan.

### Revisión sobre la app compilada

Hecha el 2026-11-14 en macOS 27.2 (Apple Silicon) sobre `Mascota.app` compilada
en modo final, con la app 11 minutos abierta, y repetida el 2026-12-02 en lo
que toca a red, dependencias y firma:

| Qué se miró | Cómo | Resultado |
|---|---|---|
| Conexiones de red | `lsof -i` sobre el proceso y sobre su auxiliar de red de WebKit | Ninguna |
| Archivos | Archivos abiertos del proceso y archivos nuevos en el equipo | Solo `~/.config/mascota/` y la caché propia de WebKit |
| Procesos lanzados | Hijos del proceso | Ninguno |
| Permisos | `codesign --entitlements`, `Info.plist` | Sin *entitlements* y sin ninguna clave de permiso |
| APIs sensibles en el binario | Símbolos importados | Solo el atajo global y «segundos desde la última entrada» (ver nota) |
| Librerías de red en el binario | `cargo tree` por destino (prueba automática) | Ninguna |
| Vulnerabilidades conocidas | `cargo audit`, `pnpm audit` | Ninguna (quedan avisos de mantenimiento, no de seguridad, casi todos en dependencias que solo se usan en Linux) |
| Ganchos de prueba | Cadenas del binario | La autoprueba y `MASCOTA_CARPETA` no existen en la compilación final |

Nota: la librería del atajo global incluye código para vigilar teclas
multimedia interceptando eventos, lo que sí pediría un permiso. Solo se activa
si el atajo es una tecla multimedia, y la app rechaza esos atajos (y los que no
llevan modificador) al leer `estado.json`.

No se pudo usar `fs_usage` (pide administrador); la lista de archivos sale de
`lsof` y de buscar archivos nuevos. Que no aparece ningún diálogo de permisos
en el primer arranque se deduce de lo anterior; no se observó en pantalla.

### Consumo en reposo

Misma sesión, tras 10 minutos sin tocarla (el perro sigue animado):

| Proceso | Memoria | CPU media |
|---|---|---|
| `mascota` | 36 MB propios (126 MB residentes contando librerías compartidas del sistema) | 0,7 % de un núcleo |
| WebKit: contenido | 36 MB residentes | 0,6 % |
| WebKit: gráficos | 27 MB residentes | 0,4 % |
| WebKit: red (sin conexiones) | 11 MB residentes | 0 % |

La app ocupa 4,4 MB en disco (9,5 MB la universal). El consumo de CPU en reposo es el de la animación
del perro; con «reducir movimiento» activado en el sistema, la animación se
detiene.

## Cambiar el aspecto

El personaje y el estilo son un **tema**: una carpeta en `src/temas/`. La
lógica (búsqueda, frases, diccionario) no sabe qué aspecto tiene.

Para cambiar de tema, edita la única línea de `src/temas/activo.ts`:

```ts
export { tema } from "./minimo";   // antes "./perro"
```

y ejecuta `pnpm iconos` para que el icono de la app y el de la barra de menús
sigan al personaje. `minimo` es un tema de ejemplo (otro personaje, otros
colores, otra tipografía) que demuestra que nada más cambia.

Para crear uno, copia `src/temas/perro/` con otro nombre y edita:

| Archivo | Contenido |
|---|---|
| `tema.css` | Colores, tipografía, medidas y formas, como variables CSS |
| `sprites.txt` | Los píxeles del personaje, en texto: un carácter es un píxel |
| `tema.json` | Tamaño de cuadro y cuántos cuadros tiene cada estado |
| `index.ts` | Une los anteriores; no se toca |

Estados que hay que dibujar: `reposo`, `hablando`, `contento` (búsqueda con
resultados) y `dormido` (silenciada). Tras editar `sprites.txt`, `pnpm sprites`
regenera `sprites.png`. `pnpm test` comprueba el tema contra el contrato
(`src/temas/contrato.ts`) y dice qué falta.

Para trabajar el diseño sin compilar la app: `pnpm dev` y abre
`http://127.0.0.1:1420` en un navegador; la interfaz funciona con datos de
muestra.

## Desarrollo

Requisitos: Node 24, pnpm 12 y Rust (la versión la fija `rust-toolchain.toml`;
`rustup` la instala sola). En macOS bastan las Command Line Tools.

```sh
pnpm install
pnpm tauri dev                   # la app, recargando al editar
pnpm test                        # lint + pruebas web + pruebas Rust + auditorías
pnpm test:local                  # lo mismo sin las auditorías (no necesita red)
pnpm tauri build --bundles app   # Mascota.app en src-tauri/target/release/bundle/macos/
pnpm empaquetar:mac              # Mascota.app universal y sin rutas personales, para repartirla
```

`pnpm auditar` necesita `cargo install cargo-audit --locked`.

### Capas

| Capa | Dónde | Qué contiene |
|---|---|---|
| Núcleo | `src/nucleo/`, `src-tauri/src/nucleo/` | Búsqueda, motor de frases, diccionario, verificación, geometría. Funciones puras: sin Tauri, sin disco, sin reloj |
| Plataforma | `src-tauri/src/plataforma/` | Lo que depende del sistema (foco, inactividad, carpeta, hora). Único sitio con código de macOS o de Windows |
| Interfaz | `src/interfaz/`, `src/main.ts` | Vistas que pintan lo que decide el núcleo. Sin colores ni medidas propias |
| Tema | `src/temas/<tema>/` | Aspecto. Sin lógica |

`src/puente.ts` es el único archivo web que habla con Rust; `src/textos.ts` y
`src-tauri/src/textos.rs` tienen todos los textos.

### Autoprueba

Las compilaciones de desarrollo pueden recorrer solas la app y escribir lo que
observan (foco, búsqueda, registro, silencio…). No existe en la compilación
final.

```sh
MASCOTA_AUTOPRUEBA=1 MASCOTA_CARPETA=/tmp/mascota-prueba pnpm tauri dev
```

`MASCOTA_CARPETA` desvía la carpeta de configuración para no tocar la real.

## Licencia

[MIT](LICENSE).
