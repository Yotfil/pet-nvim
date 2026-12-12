# Spec Delta

## Purpose

Define la mascota de escritorio que acompaña al usuario durante la jornada: su presencia en pantalla, cuándo dice frases cómicas y cómo se la silencia u oculta sin que estorbe al trabajo.

## ADDED Requirements

### Requirement: Presencia en pantalla sin estorbar
La app MUST mostrar un perro en pixel art, animado, en una ventana sin marco ni fondo, siempre por encima de las demás ventanas y visible en todos los escritorios. La mascota MUST NOT quitar el foco del teclado a la aplicación activa en ningún momento salvo cuando el usuario abre la caja de búsqueda. La app MUST NOT aparecer en el Dock ni en el conmutador de aplicaciones de macOS, ni en la barra de tareas de Windows. El comportamiento MUST ser el mismo en macOS y en Windows.

#### Scenario: En reposo
- **WHEN** la app está abierta y el usuario escribe en la terminal
- **THEN** el perro se ve en una esquina de la pantalla, con su animación de reposo, y la terminal conserva el foco

#### Scenario: Clic sobre la mascota
- **WHEN** el usuario hace clic sobre el perro
- **THEN** el perro reacciona y la aplicación que tenía el foco lo conserva

#### Scenario: En Windows
- **WHEN** la app está abierta en Windows y el usuario hace clic sobre el perro mientras escribe en su terminal
- **THEN** el perro reacciona, la terminal conserva el foco y la app no aparece en la barra de tareas

#### Scenario: Sin fondo
- **WHEN** hay una ventana detrás de la mascota
- **THEN** se ve el contenido de esa ventana alrededor del perro

### Requirement: Una sola mascota abierta
En cada momento MUST haber como mucho una instancia de la app abierta por usuario. Si se intenta abrir otra mientras ya hay una, la nueva MUST terminar de inmediato sin mostrar nada y sin alterar la que está abierta, se abra como se abra (desde el icono, desde una copia de la app o ejecutando el programa directamente). Si la app se cierra de forma inesperada, MUST poder abrirse de nuevo sin ningún paso manual.

#### Scenario: Abrir una segunda vez
- **WHEN** la mascota está abierta y el usuario vuelve a abrir la app
- **THEN** sigue habiendo un solo perro en pantalla y un solo icono en el área de iconos del sistema

#### Scenario: Tras un cierre inesperado
- **WHEN** la app termina de golpe y el usuario la abre de nuevo
- **THEN** la mascota arranca con normalidad

### Requirement: Mover la mascota
El usuario MUST poder arrastrar la mascota a otra posición de la pantalla, y la app MUST recordar esa posición entre reinicios.

#### Scenario: Recordar la posición
- **WHEN** el usuario arrastra el perro a la esquina inferior izquierda y reinicia la app
- **THEN** el perro aparece en la esquina inferior izquierda

### Requirement: Frases reactivas
La mascota MUST decir frases cómicas en un bocadillo de texto ante estos disparadores: el inicio de la jornada (primer arranque o primera actividad del día), franjas del día (mediodía y final de la tarde), un periodo de 90 minutos de actividad continua sin una pausa de al menos 5 minutos, y una búsqueda sin resultado. Las frases MUST estar en español, MUST elegirse de la lista correspondiente al disparador sin repetir la última usada, y el bocadillo MUST desaparecer solo a los pocos segundos sin tomar el foco.

#### Scenario: Mucho rato sin pausa
- **WHEN** el usuario lleva 90 minutos usando el equipo sin una pausa de 5 minutos
- **THEN** el perro muestra una frase que invita a descansar

#### Scenario: Búsqueda sin resultado
- **WHEN** el usuario busca algo que no devuelve ningún atajo
- **THEN** el perro muestra una frase de la lista de "sin resultado"

#### Scenario: El bocadillo se va solo
- **WHEN** el perro muestra una frase y el usuario no hace nada
- **THEN** el bocadillo desaparece en menos de 10 segundos y el foco no cambió en ningún momento

### Requirement: Frases espaciadas
Entre dos frases espontáneas (las que no responden a una acción del usuario) MUST pasar al menos 20 minutos. Un disparador que ocurra antes MUST descartarse, no acumularse. Las frases que responden a una acción directa del usuario (clic en la mascota, búsqueda sin resultado) no cuentan para ese intervalo.

#### Scenario: Dos disparadores seguidos
- **WHEN** el perro dijo una frase espontánea hace 5 minutos y llega el disparador de mediodía
- **THEN** el perro no dice nada, ni entonces ni más tarde por ese disparador

#### Scenario: Reacción directa
- **WHEN** el perro dijo una frase espontánea hace 5 minutos y el usuario hace una búsqueda sin resultado
- **THEN** el perro muestra la frase de "sin resultado"

### Requirement: Frases editables
Las frases MUST leerse de un archivo de texto en la carpeta de configuración de la mascota, agrupadas por disparador, creado con las frases iniciales si no existe. Si el archivo no es válido, la mascota MUST usar las frases iniciales.

#### Scenario: Frase propia
- **WHEN** el usuario añade una frase a la lista de "sin pausa" y reinicia la app
- **THEN** esa frase puede aparecer cuando salte ese disparador

### Requirement: Menú en el área de iconos del sistema
La app MUST mostrar un icono en la barra de menús de macOS y en la bandeja del sistema de Windows con las opciones: silenciar 1 hora, silenciar hasta mañana, reactivar (solo cuando está silenciada), ocultar o mostrar la mascota, abrir el diccionario en el editor por defecto, abrir la lista de comandos del shell en el editor por defecto, y salir.

#### Scenario: Silenciar una hora
- **WHEN** el usuario elige "Silenciar 1 hora"
- **THEN** el perro no dice ninguna frase durante la hora siguiente y después vuelve a hablar

#### Scenario: Silenciar hasta mañana
- **WHEN** el usuario elige "Silenciar hasta mañana" a las 16:00
- **THEN** el perro no dice ninguna frase el resto del día, ni aunque se reinicie la app, y vuelve a hablar al día siguiente

#### Scenario: Silenciada pero útil
- **WHEN** la mascota está silenciada y el usuario abre la caja de búsqueda
- **THEN** la búsqueda funciona con normalidad y el perro no dice frases, tampoco la de "sin resultado"

#### Scenario: Reactivar
- **WHEN** la mascota está silenciada y el usuario elige "Reactivar"
- **THEN** el perro puede volver a decir frases

#### Scenario: Ocultar y mostrar
- **WHEN** el usuario elige "Ocultar mascota" y más tarde "Mostrar mascota"
- **THEN** el perro desaparece de la pantalla y reaparece en la misma posición

#### Scenario: Salir
- **WHEN** el usuario elige "Salir"
- **THEN** la app se cierra, el perro desaparece y el atajo global deja de responder

### Requirement: Aspecto sustituible
El personaje y el estilo visual (sprites, colores, tipografía, forma del bocadillo y de la caja) MUST poder sustituirse cambiando únicamente los archivos del tema, sin modificar el diccionario, las frases, las reglas de búsqueda ni el comportamiento descrito en estas specs.

#### Scenario: Cambiar de personaje
- **WHEN** se sustituye el tema del perro por otro tema con los mismos estados (reposo, hablando, contento, dormido)
- **THEN** la app muestra el nuevo personaje y la búsqueda, las frases y el menú se comportan exactamente igual

#### Scenario: Tema incompleto
- **WHEN** un tema no define alguno de los estados requeridos
- **THEN** la comprobación de temas del proyecto lo señala antes de compilar la app
