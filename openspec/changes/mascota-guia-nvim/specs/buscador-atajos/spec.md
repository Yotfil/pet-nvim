# Spec Delta

## Purpose

Permite consultar atajos de Neovim desde cualquier app escribiendo palabras clave en una caja que se abre con un atajo global, responde al instante sin red y devuelve el foco al cerrarse.

## ADDED Requirements

### Requirement: Abrir la caja con el atajo global
La app MUST abrir la caja de búsqueda, con el cursor de texto ya dentro, cuando el usuario pulsa Ctrl + Shift + Espacio desde cualquier aplicación. Si la caja ya está abierta, el mismo atajo MUST cerrarla.

#### Scenario: Abrir desde la terminal
- **WHEN** el usuario está escribiendo en la terminal y pulsa Ctrl + Shift + Espacio
- **THEN** la caja aparece junto a la mascota y lo siguiente que escribe entra en la caja, sin ningún clic

#### Scenario: Alternar con el mismo atajo
- **WHEN** la caja está abierta y el usuario pulsa Ctrl + Shift + Espacio
- **THEN** la caja se cierra y el foco vuelve a la aplicación anterior

#### Scenario: Mascota oculta
- **WHEN** la mascota está oculta desde el menú y el usuario pulsa Ctrl + Shift + Espacio
- **THEN** la caja se abre igualmente

### Requirement: Cerrar y devolver el foco
Al pulsar `Esc`, la app MUST cerrar la caja y devolver el foco del teclado a la aplicación y ventana que lo tenían antes de abrirla, sin que el usuario tenga que hacer clic ni cambiar de app. La caja MUST abrirse vacía la siguiente vez.

#### Scenario: Volver a la terminal
- **WHEN** el usuario abrió la caja desde Neovim en la terminal y pulsa `Esc`
- **THEN** la caja desaparece y la siguiente tecla que pulsa la recibe Neovim

#### Scenario: Reabrir tras cerrar
- **WHEN** el usuario cierra la caja con texto escrito y la vuelve a abrir
- **THEN** la caja está vacía

### Requirement: Filtrar mientras se escribe
La app MUST actualizar los resultados con cada pulsación, sin esperar a `Enter` y sin usar la red. La búsqueda MUST recorrer todas las listas del menú a la vez, sea cual sea la elegida. Una entrada coincide cuando cada palabra de la consulta aparece como fragmento en el texto combinado de su acción, grupo, teclas y claves. La comparación MUST ignorar mayúsculas y tildes.

#### Scenario: Sinónimo en las claves
- **WHEN** el usuario escribe `ocultar barra`
- **THEN** aparece la entrada `<leader> e` "Abrir o cerrar el explorador de archivos", cuyas claves incluyen "barra" y "ocultar"

#### Scenario: Consulta por tema
- **WHEN** el usuario escribe `Navegación entre líneas`
- **THEN** aparecen las entradas del grupo de movimiento entre líneas, entre ellas `j / k`, `gg` y `G`

#### Scenario: Tildes y mayúsculas
- **WHEN** el usuario escribe `NAVEGACION`
- **THEN** obtiene los mismos resultados que con `navegación`

#### Scenario: Todas las palabras deben coincidir
- **WHEN** el usuario escribe `cerrar pestaña`
- **THEN** aparece "Cerrar pestaña" y no aparece "Cerrar el archivo actual"

#### Scenario: Sin red
- **WHEN** el equipo no tiene conexión y el usuario busca
- **THEN** los resultados aparecen igual que con conexión

#### Scenario: Mismo comportamiento en Windows
- **WHEN** el usuario pulsa Ctrl + Shift + Espacio en Windows desde su terminal, busca y pulsa `Esc`
- **THEN** la caja se abre con el cursor dentro, filtra igual que en macOS y el foco vuelve a la ventana de la terminal

### Requirement: Presentación de los resultados
Cada resultado MUST mostrar las teclas, la acción y el grupo, y MUST distinguir visualmente los atajos propios del usuario (★). Los resultados MUST ordenarse poniendo primero las entradas donde la consulta coincide en la acción o las claves y después las que solo coinciden por el grupo, conservando dentro de cada bloque el orden del diccionario.

#### Scenario: Atajo propio marcado
- **WHEN** el usuario escribe `guardar`
- **THEN** el resultado `<leader> w` "Guardar" aparece marcado con ★

#### Scenario: Coincidencia directa primero
- **WHEN** una consulta coincide con la acción de una entrada y solo con el nombre del grupo de otra
- **THEN** la primera aparece antes que la segunda

### Requirement: Menú de listas
La caja MUST mostrar, encima del campo de búsqueda, un menú con una opción por lista (Neovim y Shell), con la elegida destacada. Con la caja vacía o viendo un grupo, las flechas ← → MUST cambiar de lista, dando la vuelta por los extremos, sin que el cursor de texto salga del campo; un clic en una opción MUST elegirla. Con una búsqueda escrita, ← → MUST mover el cursor por el texto. Los resultados de una búsqueda MUST poner primero los de la lista elegida y después los de las demás, y cada resultado MUST indicar de qué lista sale. La lista elegida MUST conservarse al cerrar y reabrir la caja mientras la app siga abierta.

#### Scenario: Cambiar de lista con las flechas
- **WHEN** el usuario abre la caja y pulsa →
- **THEN** el menú destaca «Shell» y la caja muestra los grupos de los comandos del shell

#### Scenario: Volver desde un grupo
- **WHEN** el usuario está viendo un grupo del shell y pulsa ←
- **THEN** ve los grupos de Neovim

#### Scenario: La búsqueda mira en las dos listas
- **WHEN** el usuario escribe `copiar` con «Neovim» elegida
- **THEN** aparecen primero los atajos de Neovim para copiar y después los comandos del shell, entre ellos `cp origen destino`, cada uno con el nombre de su lista

#### Scenario: Las flechas no interrumpen la escritura
- **WHEN** el usuario ha escrito `copiar` y pulsa ←
- **THEN** el cursor se mueve dentro del texto y la lista elegida no cambia

### Requirement: Lista de grupos
Con la caja vacía o con la consulta `comandos`, la app MUST mostrar solo la lista de grupos de la lista elegida en el menú con el número de entradas de cada uno. Al elegir un grupo (flechas y `Enter`, o clic), MUST mostrar los atajos de ese grupo.

#### Scenario: Ver los grupos
- **WHEN** el usuario escribe `comandos`
- **THEN** ve los nombres de los grupos y ningún atajo individual

#### Scenario: Elegir un grupo
- **WHEN** el usuario baja con la flecha hasta "Pestañas" y pulsa `Enter`
- **THEN** ve los atajos del grupo "Pestañas"

#### Scenario: Volver a los grupos
- **WHEN** el usuario está viendo un grupo y borra el contenido de la caja
- **THEN** vuelve a ver la lista de grupos

### Requirement: Búsqueda sin resultado
Cuando ninguna entrada coincide, la app MUST decirlo de forma visible en la caja. Si la caja se cierra, o se pulsa `Enter`, con una consulta no vacía y sin resultados, la app MUST añadir una línea con la fecha y la consulta al registro de búsquedas sin resultado en la carpeta de configuración de la mascota.

#### Scenario: Aviso en la caja
- **WHEN** el usuario escribe `plegar código` y no hay ninguna entrada que coincida
- **THEN** la caja muestra que no hay resultados

#### Scenario: Queda registrada
- **WHEN** el usuario cierra la caja con `plegar código` escrito y sin resultados
- **THEN** el registro gana una línea con la fecha y `plegar código`

#### Scenario: Las búsquedas con resultado no se registran
- **WHEN** el usuario cierra la caja tras una consulta que mostraba resultados
- **THEN** el registro no cambia
