//! Única puerta de entrada y salida a disco de la app con ventana.
//!
//! Todo se lee y se escribe dentro de la carpeta de configuración de la
//! mascota, y solo en los archivos de la lista cerrada [`Archivo`]: ninguna
//! función de este módulo acepta una ruta.

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::PathBuf;

/// Tamaño máximo de cualquier archivo que la app lee o deja crecer.
pub const LIMITE_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Archivo {
    Atajos,
    Shell,
    Frases,
    SinResultado,
    Estado,
}

impl Archivo {
    #[cfg(test)]
    pub const TODOS: [Archivo; 5] = [
        Archivo::Atajos,
        Archivo::Shell,
        Archivo::Frases,
        Archivo::SinResultado,
        Archivo::Estado,
    ];

    pub const fn nombre(self) -> &'static str {
        match self {
            Archivo::Atajos => "atajos.toml",
            Archivo::Shell => "shell.toml",
            Archivo::Frases => "frases.toml",
            Archivo::SinResultado => "sin-resultado.log",
            Archivo::Estado => "estado.json",
        }
    }
}

#[derive(Debug)]
pub enum ErrorArchivo {
    /// El archivo supera [`LIMITE_BYTES`] y no se carga.
    Desmesurado { nombre: &'static str, bytes: u64 },
    /// El contenido no es texto UTF-8.
    NoEsTexto { nombre: &'static str },
    Sistema { nombre: &'static str, error: io::Error },
}

impl std::fmt::Display for ErrorArchivo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorArchivo::Desmesurado { nombre, bytes } => write!(
                f,
                "{nombre} pesa {} KB y el máximo es {} KB; no se carga",
                bytes / 1024,
                LIMITE_BYTES / 1024
            ),
            ErrorArchivo::NoEsTexto { nombre } => write!(f, "{nombre} no es texto UTF-8"),
            ErrorArchivo::Sistema { nombre, error } => write!(f, "{nombre}: {error}"),
        }
    }
}

impl std::error::Error for ErrorArchivo {}

/// La carpeta de configuración de la mascota.
#[derive(Clone, Debug)]
pub struct Carpeta {
    raiz: PathBuf,
}

impl Carpeta {
    /// `raiz` la da la capa de plataforma (o un directorio temporal en pruebas).
    pub fn nueva(raiz: PathBuf) -> Self {
        Self { raiz }
    }

    #[cfg(test)]
    pub fn raiz(&self) -> &std::path::Path {
        &self.raiz
    }

    pub fn ruta(&self, archivo: Archivo) -> PathBuf {
        self.raiz.join(archivo.nombre())
    }

    fn error(archivo: Archivo) -> impl Fn(io::Error) -> ErrorArchivo {
        move |error| ErrorArchivo::Sistema { nombre: archivo.nombre(), error }
    }

    fn asegurar_carpeta(&self, archivo: Archivo) -> Result<(), ErrorArchivo> {
        fs::create_dir_all(&self.raiz).map_err(Self::error(archivo))
    }

    /// Reserva la carpeta para este proceso. Devuelve el cerrojo, que hay que
    /// conservar mientras la app esté abierta, o `None` si ya lo tiene otro
    /// proceso: la mascota ya está abierta. El sistema lo libera solo cuando
    /// el proceso termina, aunque sea de golpe, así que nunca queda atascado.
    pub fn reservar(&self) -> Result<Option<fs::File>, ErrorArchivo> {
        const NOMBRE: &str = "mascota.lock";
        let error = |error| ErrorArchivo::Sistema { nombre: NOMBRE, error };
        fs::create_dir_all(&self.raiz).map_err(error)?;
        let cerrojo = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.raiz.join(NOMBRE))
            .map_err(error)?;
        match cerrojo.try_lock() {
            Ok(()) => Ok(Some(cerrojo)),
            Err(fs::TryLockError::WouldBlock) => Ok(None),
            Err(fs::TryLockError::Error(e)) => Err(error(e)),
        }
    }

    /// Fecha de modificación y tamaño, para saber si el archivo cambió sin
    /// leerlo. `None` si no existe.
    pub fn huella(&self, archivo: Archivo) -> Option<(std::time::SystemTime, u64)> {
        let datos = fs::metadata(self.ruta(archivo)).ok()?;
        Some((datos.modified().ok()?, datos.len()))
    }

    /// Lee un archivo como texto. `None` si no existe. Nunca lee más de
    /// [`LIMITE_BYTES`], aunque el archivo crezca mientras se lee.
    pub fn leer(&self, archivo: Archivo) -> Result<Option<String>, ErrorArchivo> {
        let fichero = match fs::File::open(self.ruta(archivo)) {
            Ok(fichero) => fichero,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(Self::error(archivo)(error)),
        };
        let bytes = fichero.metadata().map_err(Self::error(archivo))?.len();
        if bytes > LIMITE_BYTES {
            return Err(ErrorArchivo::Desmesurado { nombre: archivo.nombre(), bytes });
        }
        let mut datos = Vec::new();
        fichero
            .take(LIMITE_BYTES + 1)
            .read_to_end(&mut datos)
            .map_err(Self::error(archivo))?;
        if datos.len() as u64 > LIMITE_BYTES {
            return Err(ErrorArchivo::Desmesurado {
                nombre: archivo.nombre(),
                bytes: datos.len() as u64,
            });
        }
        String::from_utf8(datos)
            .map(Some)
            .map_err(|_| ErrorArchivo::NoEsTexto { nombre: archivo.nombre() })
    }

    /// Crea el archivo con `contenido` solo si no existe. Devuelve `true` si
    /// lo creó; uno existente no se toca nunca.
    pub fn crear_si_falta(&self, archivo: Archivo, contenido: &str) -> Result<bool, ErrorArchivo> {
        self.asegurar_carpeta(archivo)?;
        match OpenOptions::new().write(true).create_new(true).open(self.ruta(archivo)) {
            Ok(mut fichero) => {
                fichero.write_all(contenido.as_bytes()).map_err(Self::error(archivo))?;
                Ok(true)
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(false),
            Err(error) => Err(Self::error(archivo)(error)),
        }
    }

    /// Sustituye el contenido del archivo (escribe aparte y renombra, para no
    /// dejarlo a medias si la app se cierra en mitad).
    pub fn escribir(&self, archivo: Archivo, contenido: &str) -> Result<(), ErrorArchivo> {
        self.asegurar_carpeta(archivo)?;
        let temporal = self.raiz.join(format!("{}.tmp", archivo.nombre()));
        fs::write(&temporal, contenido).map_err(Self::error(archivo))?;
        fs::rename(&temporal, self.ruta(archivo)).map_err(Self::error(archivo))
    }

    /// Añade una línea al final. Si con ella el archivo superaría
    /// [`LIMITE_BYTES`], antes se descartan las líneas más antiguas hasta
    /// dejarlo en la mitad del límite.
    pub fn anexar_linea(&self, archivo: Archivo, linea: &str) -> Result<(), ErrorArchivo> {
        self.asegurar_carpeta(archivo)?;
        let ruta = self.ruta(archivo);
        let actual = fs::metadata(&ruta).map(|m| m.len()).unwrap_or(0);
        if actual + linea.len() as u64 + 1 > LIMITE_BYTES {
            let datos = fs::read(&ruta).map_err(Self::error(archivo))?;
            let desde = datos.len().saturating_sub((LIMITE_BYTES / 2) as usize);
            let corte = datos[desde..]
                .iter()
                .position(|&b| b == b'\n')
                .map_or(datos.len(), |i| desde + i + 1);
            let temporal = self.raiz.join(format!("{}.tmp", archivo.nombre()));
            fs::write(&temporal, &datos[corte..]).map_err(Self::error(archivo))?;
            fs::rename(&temporal, &ruta).map_err(Self::error(archivo))?;
        }
        let mut fichero = OpenOptions::new()
            .append(true)
            .create(true)
            .open(&ruta)
            .map_err(Self::error(archivo))?;
        fichero
            .write_all(format!("{linea}\n").as_bytes())
            .map_err(Self::error(archivo))
    }
}

#[cfg(test)]
pub mod pruebas {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Carpeta temporal propia de cada prueba; se borra al soltarla.
    pub struct Temporal(pub Carpeta);

    impl Temporal {
        pub fn nueva() -> Self {
            static N: AtomicU32 = AtomicU32::new(0);
            let raiz = std::env::temp_dir().join(format!(
                "mascota-prueba-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = fs::remove_dir_all(&raiz);
            Temporal(Carpeta::nueva(raiz.join("mascota")))
        }
    }

    impl Drop for Temporal {
        fn drop(&mut self) {
            if let Some(padre) = self.0.raiz().parent() {
                let _ = fs::remove_dir_all(padre);
            }
        }
    }

    #[test]
    fn todas_las_rutas_quedan_dentro_de_la_carpeta() {
        let t = Temporal::nueva();
        for archivo in Archivo::TODOS {
            let ruta = t.0.ruta(archivo);
            assert_eq!(ruta.parent(), Some(t.0.raiz()), "{archivo:?}");
            let nombre = archivo.nombre();
            assert!(!nombre.contains(['/', '\\']) && !nombre.contains(".."), "{nombre}");
        }
    }

    #[test]
    fn solo_una_instancia_puede_reservar_la_carpeta() {
        let t = Temporal::nueva();
        let primera = t.0.reservar().unwrap();
        assert!(primera.is_some());
        assert!(t.0.reservar().unwrap().is_none(), "con la primera abierta, la segunda no entra");
        assert!(t.0.reservar().unwrap().is_none(), "ni la tercera");
        drop(primera);
        assert!(t.0.reservar().unwrap().is_some(), "al cerrarse la primera, queda libre");
    }

    #[test]
    fn leer_un_archivo_que_no_existe_no_es_un_error() {
        let t = Temporal::nueva();
        assert!(t.0.leer(Archivo::Atajos).unwrap().is_none());
    }

    #[test]
    fn rechaza_un_archivo_de_mas_de_1_mb() {
        let t = Temporal::nueva();
        t.0.escribir(Archivo::Atajos, &"a".repeat(LIMITE_BYTES as usize)).unwrap();
        assert!(t.0.leer(Archivo::Atajos).unwrap().is_some());
        t.0.escribir(Archivo::Atajos, &"a".repeat(LIMITE_BYTES as usize + 1)).unwrap();
        assert!(matches!(
            t.0.leer(Archivo::Atajos),
            Err(ErrorArchivo::Desmesurado { .. })
        ));
    }

    #[test]
    fn rechaza_lo_que_no_es_texto() {
        let t = Temporal::nueva();
        fs::create_dir_all(t.0.raiz()).unwrap();
        fs::write(t.0.ruta(Archivo::Atajos), [0xff, 0xfe, 0x00]).unwrap();
        assert!(matches!(t.0.leer(Archivo::Atajos), Err(ErrorArchivo::NoEsTexto { .. })));
    }

    #[test]
    fn crear_si_falta_no_pisa_uno_existente() {
        let t = Temporal::nueva();
        assert!(t.0.crear_si_falta(Archivo::Atajos, "inicial").unwrap());
        t.0.escribir(Archivo::Atajos, "editado por el usuario").unwrap();
        assert!(!t.0.crear_si_falta(Archivo::Atajos, "inicial").unwrap());
        assert_eq!(t.0.leer(Archivo::Atajos).unwrap().unwrap(), "editado por el usuario");
    }

    #[test]
    fn anexar_trunca_al_superar_el_limite() {
        let t = Temporal::nueva();
        let linea = "x".repeat(1023);
        for _ in 0..1024 {
            t.0.anexar_linea(Archivo::SinResultado, &linea).unwrap();
        }
        assert_eq!(fs::metadata(t.0.ruta(Archivo::SinResultado)).unwrap().len(), LIMITE_BYTES);
        t.0.anexar_linea(Archivo::SinResultado, "la ultima").unwrap();
        let texto = t.0.leer(Archivo::SinResultado).unwrap().unwrap();
        assert!(texto.len() as u64 <= LIMITE_BYTES / 2 + 1024);
        assert!(texto.ends_with("la ultima\n"));
        assert!(texto.lines().all(|l| l == linea || l == "la ultima"), "líneas enteras");
    }
}
