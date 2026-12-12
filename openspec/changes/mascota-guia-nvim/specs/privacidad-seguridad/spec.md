# Spec Delta

## Purpose

Fija los límites de acceso de la mascota al equipo del usuario: qué puede leer, escribir y ejecutar, para que una app que está abierta toda la jornada no sea una vía de riesgo ni de fuga de información.

## ADDED Requirements

### Requirement: Sin red
La app MUST NOT abrir ninguna conexión de red, ni saliente ni entrante: sin telemetría, sin actualización automática, sin cargar recursos remotos (fuentes, imágenes, scripts) y sin puertos a la escucha. Esto MUST cumplirse también en el modo de verificación.

#### Scenario: Jornada completa sin tráfico
- **WHEN** la app compilada funciona durante una sesión de uso con búsquedas, frases y cambios de silencio
- **THEN** un monitor de red no registra ninguna conexión iniciada por la app

#### Scenario: Recursos locales
- **WHEN** se inspecciona la interfaz de la app
- **THEN** todos sus recursos se cargan desde el propio paquete de la app y la política de contenido bloquea cualquier origen externo

### Requirement: Archivos solo en su carpeta
La app con ventana MUST leer y escribir únicamente dentro de su carpeta de configuración (diccionario, lista de comandos del shell, frases, registro de búsquedas sin resultado y estado). MUST NOT leer ni escribir ningún otro archivo del usuario. La interfaz MUST NOT tener acceso directo al sistema de archivos: solo puede pedir las operaciones concretas que la app define, y ninguna de ellas acepta una ruta elegida por la interfaz. La única excepción es la carpeta de caché que el motor web del sistema crea para la app; la app MUST NOT guardar datos propios en ella (sin almacenamiento del navegador ni cookies).

#### Scenario: Nada fuera de la carpeta
- **WHEN** se usan todas las funciones de la app con ventana
- **THEN** los únicos archivos del usuario creados, leídos o modificados están en la carpeta de configuración de la mascota, aparte de la caché propia del motor web

#### Scenario: Sin almacenamiento del navegador
- **WHEN** se revisa el código de la interfaz
- **THEN** no usa `localStorage`, `sessionStorage`, cookies ni IndexedDB

#### Scenario: La interfaz no elige rutas
- **WHEN** se revisan las operaciones que la interfaz puede pedir a la app
- **THEN** ninguna recibe una ruta de archivo, una orden a ejecutar o una dirección como parámetro

### Requirement: Sin ejecutar otros programas desde la app con ventana
La app con ventana MUST NOT ejecutar otros programas ni órdenes del sistema, con una única excepción: abrir uno de sus dos archivos de listas (el diccionario de atajos o la lista de comandos del shell) con el editor por defecto cuando el usuario lo pide desde el menú. Qué archivo se abre MUST decidirlo la opción elegida, nunca un dato. El modo de verificación, invocado a mano por el usuario, MUST ejecutar únicamente `nvim` con argumentos fijos, sin pasar por un intérprete de órdenes, y MUST limitarse a leer.

#### Scenario: Abrir el diccionario
- **WHEN** el usuario elige "Abrir diccionario" en el menú
- **THEN** se abre exactamente el archivo de diccionario de la carpeta de configuración y nada más

#### Scenario: Abrir los comandos del shell
- **WHEN** el usuario elige "Abrir comandos del shell" en el menú
- **THEN** se abre exactamente `shell.toml` de la carpeta de configuración y nada más

#### Scenario: La verificación no modifica nada
- **WHEN** el usuario ejecuta la verificación
- **THEN** ni el diccionario ni la configuración de Neovim cambian

### Requirement: Sin permisos especiales del sistema
La app MUST funcionar sin privilegios de administrador y sin solicitar permisos de accesibilidad, monitorización de entrada, grabación de pantalla, cámara, micrófono, contactos ni ubicación. MUST NOT leer las teclas que el usuario pulsa en otras aplicaciones, el portapapeles ni el contenido de otras ventanas. Para detectar pausas solo MAY consultar cuánto tiempo hace de la última actividad de entrada.

#### Scenario: Primer arranque sin diálogos de permisos
- **WHEN** el usuario instala y abre la app por primera vez
- **THEN** el sistema no muestra ninguna solicitud de permisos y la app funciona completa

#### Scenario: Solo el atajo global
- **WHEN** el usuario escribe en otra aplicación con la app abierta
- **THEN** la app no recibe ninguna tecla salvo la combinación del atajo global

### Requirement: El contenido editable se trata como texto
El contenido del diccionario y de las frases MUST mostrarse siempre como texto literal: nunca se interpreta como HTML, script ni orden. Un archivo de diccionario o de frases mayor de 1 MB MUST rechazarse con un aviso en lugar de cargarse.

#### Scenario: Entrada con marcado
- **WHEN** una entrada del diccionario tiene como acción `<img src=x onerror=alert(1)>`
- **THEN** la caja muestra ese texto tal cual y no se ejecuta nada

#### Scenario: Archivo desmesurado
- **WHEN** el archivo de diccionario pesa más de 1 MB
- **THEN** la app no lo carga, avisa en la caja y sigue con la última versión válida

### Requirement: Los datos no salen del equipo
El registro de búsquedas sin resultado y el estado de la app MUST guardarse solo en la carpeta de configuración, en archivos de texto que el usuario puede leer y borrar. La app MUST NOT registrar las búsquedas que sí tienen resultado.

#### Scenario: Borrar el registro
- **WHEN** el usuario borra el archivo de búsquedas sin resultado
- **THEN** la app sigue funcionando y lo vuelve a crear solo cuando haya una nueva búsqueda sin resultado
