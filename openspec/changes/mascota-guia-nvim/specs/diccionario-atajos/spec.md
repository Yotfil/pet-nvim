# Spec Delta

## Purpose

Define el diccionario local de atajos de Neovim: un archivo de texto que el usuario edita a mano, con sus grupos y sinónimos en español, y la verificación que evita que se desfase respecto a su configuración real.

## ADDED Requirements

### Requirement: Diccionario en un archivo de texto editable
El diccionario MUST vivir en un único archivo de texto legible dentro de la carpeta de configuración de la mascota (`~/.config/mascota/` en macOS, `%APPDATA%\mascota\` en Windows). Cada entrada MUST tener grupo, teclas y acción, y MAY tener una lista de claves (sinónimos), la marca de atajo propio y la marca de mapeo verificable. Si el archivo no existe al arrancar, la app MUST crearlo con el diccionario inicial y MUST NOT sobrescribir uno existente.

#### Scenario: Primer arranque
- **WHEN** la app arranca y no existe el archivo de diccionario
- **THEN** lo crea con el diccionario inicial y la búsqueda funciona de inmediato

#### Scenario: Se respetan las ediciones del usuario
- **WHEN** la app arranca o se actualiza y el archivo ya existe
- **THEN** el archivo queda intacto

#### Scenario: Entrada mínima
- **WHEN** el usuario añade una entrada solo con grupo, teclas y acción
- **THEN** la entrada es válida y aparece en las búsquedas

### Requirement: Contenido del diccionario inicial
El diccionario inicial MUST contener entre 250 y 300 entradas en español: todos los atajos de la chuleta del usuario (con los propios marcados ★ y `<leader> ac` para abrir Claude Code en lugar del desfasado `<leader> aa` = Copilot Chat), el Vim esencial — moverse entre líneas y por el texto, modos, copiar/pegar, buscar/reemplazar y deshacer/rehacer — y los atajos de los plugins instalados en la configuración de Neovim del usuario: Git y GitHub, LSP y lenguajes, errores y tareas, buscador, interfaz, barra de pestañas y de estado, sesiones, IA y gestión de plugins, incluidas las teclas que solo funcionan dentro del buscador, del explorador de archivos y de las listas de GitHub. Cada entrada MUST llevar claves con las palabras con que el usuario la buscaría cuando difieren del texto de la acción.

#### Scenario: Cubre los ejemplos del usuario
- **WHEN** se busca `ocultar barra` y `navegación entre líneas` sobre el diccionario inicial
- **THEN** ambas consultas devuelven resultados

#### Scenario: Cubre GitHub
- **WHEN** se busca `github`
- **THEN** aparecen los issues y los pull requests (`<leader> gi`, `<leader> gp`) y abrir el archivo en GitHub (`<leader> gB`)

#### Scenario: Cubre la barra de estado
- **WHEN** se busca `barra de estado`
- **THEN** aparecen las órdenes para mostrarla y ocultarla

#### Scenario: Cubre la chuleta
- **WHEN** se recorre cada atajo de la chuleta del usuario
- **THEN** cada uno tiene su entrada, y los marcados ★ en la chuleta están marcados como propios

#### Scenario: Atajo de IA corregido
- **WHEN** se busca `claude`
- **THEN** aparece `<leader> ac` como abrir o cerrar Claude Code y `<leader> aa` como aceptar el diff

### Requirement: Los cambios se ven sin reiniciar
Después de que el usuario guarde el archivo de diccionario, la siguiente apertura de la caja MUST reflejar su contenido actual, sin reiniciar la app.

#### Scenario: Añadir un sinónimo
- **WHEN** el usuario añade la clave "panel" a una entrada, guarda y abre la caja
- **THEN** buscar `panel` devuelve esa entrada

### Requirement: Archivo con errores
Si el archivo no se puede interpretar o una entrada no tiene grupo, teclas o acción, la app MUST seguir funcionando con la última versión válida cargada y MUST mostrar en la caja un aviso con la ubicación del error (línea o entrada). La app MUST NOT modificar ni borrar el archivo defectuoso.

#### Scenario: Error de sintaxis al editar
- **WHEN** el usuario guarda el archivo con un error de sintaxis y abre la caja
- **THEN** la caja avisa del error indicando dónde está y la búsqueda sigue funcionando con el contenido anterior

#### Scenario: Error ya presente al arrancar
- **WHEN** la app arranca y el archivo existente no es válido
- **THEN** la caja avisa del error, no ofrece resultados y el archivo queda como estaba

### Requirement: Verificación contra la configuración de Neovim
La app MUST ofrecer un comando de verificación, ejecutable desde la terminal, que compare el diccionario con los mapeos reales de la configuración de Neovim del usuario e informe, sin modificar ningún archivo, de: (a) entradas marcadas como mapeo cuyas teclas ya no existen en Neovim, (b) entradas cuyas teclas existen pero cuya descripción en Neovim no corresponde con una registrada antes como buena, y (c) mapeos definidos en los archivos propios del usuario que no tienen entrada. La verificación MUST ejecutarse solo cuando el usuario la invoca explícitamente; la app con ventana MUST NOT lanzarla por su cuenta. Las entradas de Vim incorporado (no marcadas como mapeo) MUST quedar fuera de la comprobación. El comando MUST terminar con código 0 cuando no hay hallazgos y distinto de 0 cuando los hay o no puede ejecutarse.

#### Scenario: Diccionario al día
- **WHEN** el usuario ejecuta la verificación y todo corresponde
- **THEN** el comando lo indica y termina con código 0

#### Scenario: Atajo desaparecido
- **WHEN** una entrada marcada como mapeo usa unas teclas que Neovim ya no tiene mapeadas
- **THEN** el informe la lista como desaparecida y el comando termina con código distinto de 0

#### Scenario: Atajo que cambió de función
- **WHEN** unas teclas del diccionario siguen mapeadas pero su descripción en Neovim es distinta de la registrada
- **THEN** el informe muestra las teclas, la acción del diccionario y la descripción actual de Neovim

#### Scenario: Atajo propio sin entrada
- **WHEN** el usuario añadió un mapeo en su `keymaps.lua` que no está en el diccionario
- **THEN** el informe lo lista como faltante

#### Scenario: Vim incorporado
- **WHEN** el diccionario contiene `gg` como entrada no marcada como mapeo
- **THEN** la verificación no la reporta

#### Scenario: Solo a petición
- **WHEN** la app está abierta durante toda la jornada y el usuario no invoca la verificación
- **THEN** la app no ejecuta Neovim ni lee su configuración en ningún momento

#### Scenario: Neovim no disponible
- **WHEN** `nvim` no está instalado o su configuración falla al cargar
- **THEN** el comando explica el motivo y termina con código distinto de 0 sin informar falsos hallazgos
