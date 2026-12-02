//! Modelo, lectura y validación del diccionario de atajos (`atajos.toml`).
//! Lo usan por igual la app con ventana y el modo `--verificar`.

use serde::{Deserialize, Serialize};
use toml::Spanned;

/// Una entrada del diccionario, ya validada.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Atajo {
    pub grupo: String,
    pub teclas: String,
    pub accion: String,
    pub claves: Vec<String>,
    /// Atajo propio del usuario (★).
    pub propio: bool,
    /// Es un mapeo de la configuración de Neovim y la verificación lo comprueba.
    #[serde(skip)]
    pub mapeo: bool,
    /// Las teclas en notación de Neovim, una por mapeo.
    #[serde(skip)]
    pub nvim: Vec<String>,
    /// Descripción de Neovim dada por buena para cada tecla de `nvim` (o vacío).
    #[serde(skip)]
    pub desc: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorDiccionario {
    /// Línea del archivo (desde 1) donde está el problema, si se conoce.
    pub linea: Option<usize>,
    pub mensaje: String,
}

impl std::fmt::Display for ErrorDiccionario {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.linea {
            Some(linea) => write!(f, "línea {linea}: {}", self.mensaje),
            None => f.write_str(&self.mensaje),
        }
    }
}

impl std::error::Error for ErrorDiccionario {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArchivoCrudo {
    #[serde(default)]
    atajo: Vec<Spanned<AtajoCrudo>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AtajoCrudo {
    grupo: Option<String>,
    teclas: Option<String>,
    accion: Option<String>,
    #[serde(default)]
    claves: Vec<String>,
    #[serde(default)]
    propio: bool,
    mapeo: Option<bool>,
    #[serde(default)]
    nvim: Vec<String>,
    desc: Option<UnaOVarias>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum UnaOVarias {
    Una(String),
    Varias(Vec<String>),
}

fn linea_de(texto: &str, posicion: usize) -> usize {
    let hasta = posicion.min(texto.len());
    texto.as_bytes()[..hasta].iter().filter(|&&b| b == b'\n').count() + 1
}

/// Pone en español los mensajes más frecuentes del parser de TOML.
fn traducir(mensaje: &str) -> String {
    let entre_comillas = |texto: &str| texto.split('`').nth(1).unwrap_or("").to_string();
    if mensaje.starts_with("unknown field") {
        format!(
            "campo desconocido `{}` (los campos son grupo, teclas, accion, claves, propio, mapeo, nvim y desc)",
            entre_comillas(mensaje)
        )
    } else if mensaje.starts_with("invalid type") {
        format!("tipo de valor incorrecto ({mensaje})")
    } else if mensaje.starts_with("duplicate key") {
        format!("campo repetido ({mensaje})")
    } else {
        format!("no se puede interpretar el archivo ({mensaje})")
    }
}

/// Interpreta el texto de `atajos.toml`. Devuelve las entradas en el orden del
/// archivo o el primer error, con su línea.
pub fn interpretar(texto: &str) -> Result<Vec<Atajo>, ErrorDiccionario> {
    let crudo: ArchivoCrudo = toml::from_str(texto).map_err(|error| ErrorDiccionario {
        linea: error.span().map(|tramo| linea_de(texto, tramo.start)),
        mensaje: traducir(error.message()),
    })?;

    let mut entradas = Vec::with_capacity(crudo.atajo.len());
    for (indice, con_tramo) in crudo.atajo.into_iter().enumerate() {
        let linea = linea_de(texto, con_tramo.span().start);
        let entrada = con_tramo.into_inner();
        let fallo = |mensaje: String| ErrorDiccionario {
            linea: Some(linea),
            mensaje: format!("entrada {}: {mensaje}", indice + 1),
        };
        let obligatorio = |valor: Option<String>, campo: &str| match valor {
            Some(valor) if !valor.trim().is_empty() => Ok(valor.trim().to_string()),
            Some(_) => Err(fallo(format!("el campo `{campo}` está vacío"))),
            None => Err(fallo(format!("falta el campo obligatorio `{campo}`"))),
        };

        let grupo = obligatorio(entrada.grupo, "grupo")?;
        let teclas = obligatorio(entrada.teclas, "teclas")?;
        let accion = obligatorio(entrada.accion, "accion")?;

        let nvim: Vec<String> = entrada.nvim.into_iter().filter(|t| !t.is_empty()).collect();
        let mapeo = entrada.mapeo.unwrap_or(!nvim.is_empty());
        if mapeo && nvim.is_empty() {
            return Err(fallo(format!(
                "`mapeo = true` necesita el campo `nvim` con las teclas en notación de Neovim ({teclas})"
            )));
        }
        let desc = match entrada.desc {
            None => Vec::new(),
            Some(UnaOVarias::Una(una)) => vec![una],
            Some(UnaOVarias::Varias(varias)) => varias,
        };
        if !desc.is_empty() && desc.len() != nvim.len() {
            return Err(fallo(format!(
                "`desc` debe tener una descripción por cada tecla de `nvim` ({} frente a {})",
                desc.len(),
                nvim.len()
            )));
        }

        entradas.push(Atajo {
            grupo,
            teclas,
            accion,
            claves: entrada.claves,
            propio: entrada.propio,
            mapeo,
            nvim,
            desc,
        });
    }
    Ok(entradas)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn entrada_completa() {
        let entradas = interpretar(
            r#"
[[atajo]]
grupo  = "Moverte entre ventanas"
teclas = "<leader> e"
accion = "Abrir o cerrar el explorador de archivos"
claves = ["barra", "lateral"]
propio = false
nvim   = ["<leader>e"]
desc   = "Explorer Snacks (root dir)"
"#,
        )
        .unwrap();
        assert_eq!(entradas.len(), 1);
        let e = &entradas[0];
        assert_eq!(e.teclas, "<leader> e");
        assert_eq!(e.claves, ["barra", "lateral"]);
        assert!(e.mapeo && !e.propio);
        assert_eq!(e.desc, ["Explorer Snacks (root dir)"]);
    }

    #[test]
    fn entrada_minima() {
        let entradas = interpretar(
            "[[atajo]]\ngrupo = \"Modos\"\nteclas = \"v\"\naccion = \"Modo visual\"\n",
        )
        .unwrap();
        let e = &entradas[0];
        assert!(e.claves.is_empty() && e.nvim.is_empty() && e.desc.is_empty());
        assert!(!e.propio && !e.mapeo);
    }

    #[test]
    fn conserva_el_orden_del_archivo() {
        let texto = "[[atajo]]\ngrupo='B'\nteclas='1'\naccion='uno'\n[[atajo]]\ngrupo='A'\nteclas='2'\naccion='dos'\n";
        let teclas: Vec<_> = interpretar(texto).unwrap().into_iter().map(|e| e.teclas).collect();
        assert_eq!(teclas, ["1", "2"]);
    }

    #[test]
    fn archivo_vacio_es_un_diccionario_sin_entradas() {
        assert!(interpretar("# solo un comentario\n").unwrap().is_empty());
    }

    #[test]
    fn sintaxis_rota_indica_la_linea() {
        let error = interpretar("[[atajo]]\ngrupo = \"Modos\"\nteclas = \"v\naccion = \"x\"\n").unwrap_err();
        assert_eq!(error.linea, Some(3));
        assert!(error.to_string().starts_with("línea 3: "), "{error}");
    }

    #[test]
    fn campo_obligatorio_ausente_indica_entrada_y_linea() {
        let texto = "[[atajo]]\ngrupo='A'\nteclas='1'\naccion='uno'\n\n[[atajo]]\ngrupo='A'\nteclas='2'\n";
        let error = interpretar(texto).unwrap_err();
        assert_eq!(error.linea, Some(6));
        assert_eq!(error.mensaje, "entrada 2: falta el campo obligatorio `accion`");
    }

    #[test]
    fn campo_obligatorio_vacio() {
        let error = interpretar("[[atajo]]\ngrupo='A'\nteclas='  '\naccion='x'\n").unwrap_err();
        assert_eq!(error.mensaje, "entrada 1: el campo `teclas` está vacío");
    }

    #[test]
    fn campo_desconocido() {
        let error = interpretar("[[atajo]]\ngrupo='A'\nteclas='1'\naccion='x'\nclave=['a']\n").unwrap_err();
        assert!(error.mensaje.contains("campo desconocido `clave`"), "{error}");
        assert!(error.linea.is_some());
    }

    #[test]
    fn mapeo_sin_teclas_de_neovim() {
        let error = interpretar("[[atajo]]\ngrupo='A'\nteclas='1'\naccion='x'\nmapeo=true\n").unwrap_err();
        assert!(error.mensaje.contains("necesita el campo `nvim`"), "{error}");
    }

    #[test]
    fn mapeo_se_puede_desactivar() {
        let e = &interpretar("[[atajo]]\ngrupo='A'\nteclas='1'\naccion='x'\nnvim=['gd']\nmapeo=false\n").unwrap()[0];
        assert!(!e.mapeo);
    }

    #[test]
    fn una_descripcion_por_tecla() {
        let base = "[[atajo]]\ngrupo='A'\nteclas='H / L'\naccion='x'\nnvim=['H','L']\n";
        assert!(interpretar(&format!("{base}desc=['Prev Buffer','Next Buffer']\n")).is_ok());
        assert!(interpretar(&format!("{base}desc='Prev Buffer'\n")).is_err());
    }

    #[test]
    fn a_la_interfaz_solo_va_lo_que_pinta() {
        let e = &interpretar("[[atajo]]\ngrupo='A'\nteclas='1'\naccion='x'\nnvim=['gd']\n").unwrap()[0];
        let json = serde_json::to_value(e).unwrap();
        let campos: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
        assert_eq!(campos, ["accion", "claves", "grupo", "propio", "teclas"]);
    }
}
