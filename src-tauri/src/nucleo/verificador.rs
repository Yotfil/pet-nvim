//! Comparación del diccionario con los mapeos reales de Neovim. Función pura:
//! recibe el volcado que produce `recursos/volcado.lua` ya como texto.

use std::collections::BTreeSet;

use serde::Deserialize;

use super::diccionario::Atajo;

pub const MARCA_INICIO: &str = "<<<MASCOTA";
pub const MARCA_FIN: &str = "MASCOTA>>>";

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Mapeo {
    pub modo: String,
    pub lhs: String,
    #[serde(default)]
    pub desc: String,
    /// Archivo que definió el mapeo, o vacío si Neovim no lo sabe.
    #[serde(default)]
    pub origen: String,
    /// El mapeo no hace nada (`<Nop>`): desactiva una tecla, no es un atajo.
    #[serde(default)]
    pub nop: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Volcado {
    pub lider: String,
    /// Carpeta de configuración de Neovim (`stdpath('config')`).
    pub config: String,
    pub mapeos: Vec<Mapeo>,
}

/// Saca el volcado de la salida de Neovim, que puede traer otros mensajes.
pub fn extraer_volcado(salida: &str) -> Result<Volcado, String> {
    let inicio = salida.find(MARCA_INICIO).ok_or("Neovim no devolvió la lista de mapeos")?;
    let resto = &salida[inicio + MARCA_INICIO.len()..];
    let fin = resto.find(MARCA_FIN).ok_or("la lista de mapeos de Neovim llegó incompleta")?;
    serde_json::from_str(&resto[..fin]).map_err(|e| format!("no se entiende la lista de mapeos de Neovim ({e})"))
}

fn nombre_canonico(nombre: &str) -> &str {
    match nombre {
        "return" | "enter" => "cr",
        "escape" => "esc",
        "backspace" => "bs",
        "delete" => "del",
        "bslash" | "backslash" => "bslash",
        otro => otro,
    }
}

/// Una tecla suelta, fuera de `<…>`.
fn canon_caracter(c: char) -> String {
    match c {
        ' ' => "<space>".into(),
        '|' => "<bar>".into(),
        '\\' => "<bslash>".into(),
        '<' => "<lt>".into(),
        otro => otro.to_string(),
    }
}

/// El contenido de un `<…>`: modificadores y tecla.
fn canon_entre_angulos(contenido: &str) -> String {
    let mut modificadores = BTreeSet::new();
    let mut resto = contenido;
    loop {
        let mut letras = resto.chars();
        match (letras.next(), letras.next(), letras.next()) {
            (Some(m), Some('-'), Some(_)) if "csamdtCSAMDT".contains(m) => {
                // Alt y Meta son la misma tecla para Neovim.
                modificadores.insert(match m.to_ascii_lowercase() {
                    'a' => 'm',
                    otra => otra,
                });
                resto = &resto[2..];
            }
            _ => break,
        }
    }
    let tecla = if resto.chars().count() == 1 {
        let c = resto.chars().next().unwrap_or(' ');
        // Con Ctrl no se distinguen mayúsculas.
        let c = if modificadores.contains(&'c') { c.to_ascii_lowercase() } else { c };
        if modificadores.is_empty() {
            return canon_caracter(c);
        }
        c.to_string()
    } else {
        nombre_canonico(&resto.to_ascii_lowercase()).to_string()
    };
    let mut salida = String::from("<");
    for m in modificadores {
        salida.push(m);
        salida.push('-');
    }
    salida.push_str(&tecla);
    salida.push('>');
    salida
}

/// Forma única de escribir unas teclas en notación de Neovim, para comparar
/// `<leader>e` del diccionario con `" e"` o `<Space>e` de Neovim.
pub fn canonizar(teclas: &str, lider: &str) -> String {
    let mut salida = String::new();
    let mut resto = teclas;
    while let Some(c) = resto.chars().next() {
        if c == '<' {
            if let Some(fin) = resto.find('>') {
                let contenido = &resto[1..fin];
                if !contenido.is_empty() && !contenido.contains([' ', '<']) {
                    if contenido.eq_ignore_ascii_case("leader") {
                        // El líder nunca contiene `<leader>`: no hay recursión sin fin.
                        salida.push_str(&canonizar(&lider.replace("<leader>", ""), ""));
                    } else {
                        salida.push_str(&canon_entre_angulos(contenido));
                    }
                    resto = &resto[fin + 1..];
                    continue;
                }
            }
        }
        salida.push_str(&canon_caracter(c));
        resto = &resto[c.len_utf8()..];
    }
    salida
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hallazgo {
    /// Teclas en notación de Neovim.
    pub nvim: String,
    /// Teclas y acción tal como están en el diccionario (vacío en faltantes).
    pub teclas: String,
    pub accion: String,
    /// Descripciones actuales en Neovim.
    pub actual: Vec<String>,
    /// Descripción registrada en el diccionario.
    pub registrada: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Informe {
    /// Entradas marcadas como mapeo cuyas teclas ya no existen en Neovim.
    pub desaparecidos: Vec<Hallazgo>,
    /// Teclas que existen pero cuya descripción ya no es la registrada.
    pub cambiados: Vec<Hallazgo>,
    /// Mapeos de los archivos propios del usuario sin entrada.
    pub faltantes: Vec<Hallazgo>,
    /// Entradas comprobadas sin descripción registrada (no es un hallazgo).
    pub sin_descripcion: Vec<Hallazgo>,
    pub comprobadas: usize,
}

impl Informe {
    pub fn hay_hallazgos(&self) -> bool {
        !(self.desaparecidos.is_empty() && self.cambiados.is_empty() && self.faltantes.is_empty())
    }
}

fn bajo_carpeta(origen: &str, carpeta: &str) -> bool {
    let limpia = |ruta: &str| ruta.replace('\\', "/").trim_end_matches('/').to_string();
    let (origen, carpeta) = (limpia(origen), limpia(carpeta));
    !carpeta.is_empty() && origen.starts_with(&format!("{carpeta}/"))
}

pub fn comparar(entradas: &[Atajo], volcado: &Volcado) -> Informe {
    let lider = &volcado.lider;
    let en_neovim: Vec<(String, &Mapeo)> =
        volcado.mapeos.iter().map(|m| (canonizar(&m.lhs, lider), m)).collect();
    let mut informe = Informe::default();
    let mut cubiertas: BTreeSet<String> = BTreeSet::new();

    for entrada in entradas {
        for (i, tecla) in entrada.nvim.iter().enumerate() {
            let canon = canonizar(tecla, lider);
            cubiertas.insert(canon.clone());
            if !entrada.mapeo {
                continue;
            }
            informe.comprobadas += 1;
            let mut actual: Vec<String> = Vec::new();
            let mut existe = false;
            for (otra, mapeo) in &en_neovim {
                if *otra == canon {
                    existe = true;
                    if !mapeo.desc.is_empty() && !actual.contains(&mapeo.desc) {
                        actual.push(mapeo.desc.clone());
                    }
                }
            }
            let registrada = entrada.desc.get(i).cloned().unwrap_or_default();
            let hallazgo = Hallazgo {
                nvim: tecla.clone(),
                teclas: entrada.teclas.clone(),
                accion: entrada.accion.clone(),
                actual: actual.clone(),
                registrada: registrada.clone(),
            };
            if !existe {
                informe.desaparecidos.push(hallazgo);
            } else if registrada.is_empty() {
                // En los atajos propios la descripción que hubiera sería la de
                // otro mapeo con las mismas teclas en otro modo: no se sugiere.
                if !actual.is_empty() && !entrada.propio {
                    informe.sin_descripcion.push(hallazgo);
                }
            } else if !actual.contains(&registrada) {
                informe.cambiados.push(hallazgo);
            }
        }
    }

    let mut vistas: BTreeSet<String> = BTreeSet::new();
    for (canon, mapeo) in &en_neovim {
        if mapeo.nop
            || mapeo.lhs.to_ascii_lowercase().starts_with("<plug>")
            || !bajo_carpeta(&mapeo.origen, &volcado.config)
            || cubiertas.contains(canon)
            || !vistas.insert(canon.clone())
        {
            continue;
        }
        informe.faltantes.push(Hallazgo {
            nvim: mapeo.lhs.clone(),
            teclas: String::new(),
            accion: String::new(),
            actual: if mapeo.desc.is_empty() { vec![] } else { vec![mapeo.desc.clone()] },
            registrada: mapeo.origen.clone(),
        });
    }
    informe
}

fn comillas(textos: &[String]) -> String {
    if textos.is_empty() {
        "(sin descripción)".into()
    } else {
        textos.iter().map(|t| format!("«{t}»")).collect::<Vec<_>>().join(" / ")
    }
}

/// El informe en texto, para la terminal.
pub fn redactar(informe: &Informe) -> String {
    let mut lineas: Vec<String> = Vec::new();
    if !informe.desaparecidos.is_empty() {
        lineas.push(format!("Ya no existen en Neovim ({}):", informe.desaparecidos.len()));
        for h in &informe.desaparecidos {
            lineas.push(format!("  {}  →  {} — {}", h.nvim, h.teclas, h.accion));
        }
        lineas.push(String::new());
    }
    if !informe.cambiados.is_empty() {
        lineas.push(format!("Cambiaron de función ({}):", informe.cambiados.len()));
        for h in &informe.cambiados {
            lineas.push(format!("  {}  →  {} — {}", h.nvim, h.teclas, h.accion));
            lineas.push(format!("      registrada: «{}»", h.registrada));
            lineas.push(format!("      en Neovim:  {}", comillas(&h.actual)));
        }
        lineas.push(String::new());
    }
    if !informe.faltantes.is_empty() {
        lineas.push(format!("Mapeos tuyos sin entrada en el diccionario ({}):", informe.faltantes.len()));
        for h in &informe.faltantes {
            lineas.push(format!("  {}  {}  ({})", h.nvim, comillas(&h.actual), h.registrada));
        }
        lineas.push(String::new());
    }
    if !informe.sin_descripcion.is_empty() {
        lineas.push(format!(
            "Sin `desc` registrada; añádela para detectar si cambian de función ({}):",
            informe.sin_descripcion.len()
        ));
        for h in &informe.sin_descripcion {
            lineas.push(format!("  {}  ahora: {}", h.nvim, comillas(&h.actual)));
        }
        lineas.push(String::new());
    }
    if informe.hay_hallazgos() {
        lineas.push(format!(
            "{} hallazgo(s) en {} mapeo(s) comprobado(s). No se ha modificado ningún archivo.",
            informe.desaparecidos.len() + informe.cambiados.len() + informe.faltantes.len(),
            informe.comprobadas
        ));
    } else {
        lineas.push(format!(
            "El diccionario está al día: {} mapeo(s) comprobado(s) contra Neovim.",
            informe.comprobadas
        ));
    }
    lineas.join("\n")
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::nucleo::diccionario::interpretar;

    const CONFIG: &str = "/Users/ana/.config/nvim";

    fn mapeo(lhs: &str, desc: &str, origen: &str) -> Mapeo {
        Mapeo { modo: "n".into(), lhs: lhs.into(), desc: desc.into(), origen: origen.into(), nop: false }
    }

    fn volcado(mapeos: Vec<Mapeo>) -> Volcado {
        Volcado { lider: " ".into(), config: CONFIG.into(), mapeos }
    }

    fn lazy(lhs: &str, desc: &str) -> Mapeo {
        mapeo(lhs, desc, "/Users/ana/.local/share/nvim/lazy/lazy.nvim/lua/lazy/core/handler/keys.lua")
    }

    fn propio(lhs: &str) -> Mapeo {
        mapeo(lhs, "", &format!("{CONFIG}/lua/config/keymaps.lua"))
    }

    const DICCIONARIO: &str = r#"
[[atajo]]
grupo = "Ventanas"
teclas = "<leader> e"
accion = "Abrir o cerrar el explorador de archivos"
nvim = ["<leader>e"]
desc = ["Explorer Snacks (root dir)"]

[[atajo]]
grupo = "Ventanas"
teclas = "ss / sv"
accion = "Dividir la ventana"
propio = true
nvim = ["ss", "sv"]

[[atajo]]
grupo = "IA"
teclas = "<leader> ac"
accion = "Abrir o cerrar Claude Code"
nvim = ["<leader>ac"]
desc = ["Toggle Claude"]

[[atajo]]
grupo = "Líneas"
teclas = "gg"
accion = "Ir a la primera línea"
"#;

    fn al_dia() -> Vec<Mapeo> {
        vec![
            lazy(" e", "Explorer Snacks (root dir)"),
            lazy(" ac", "Toggle Claude"),
            propio("ss"),
            propio("sv"),
            mapeo("Y", ":help Y-default", "vim/_core/defaults"),
        ]
    }

    #[test]
    fn canoniza_las_distintas_formas_de_escribir_las_mismas_teclas() {
        for (a, b) in [
            ("<leader>e", " e"),
            ("<leader>e", "<Space>e"),
            ("<leader><space>", "  "),
            ("<C-h>", "<C-H>"),
            ("<c-h>", "<C-H>"),
            ("<A-j>", "<M-j>"),
            ("<Tab>", "<tab>"),
            ("<S-Tab>", "<s-tab>"),
            ("<leader>|", "<Space><Bar>"),
            ("<CR>", "<Return>"),
            ("<C-Up>", "<c-up>"),
            ("<lt>", "<"),
            ("<leader>s\"", " s\""),
        ] {
            assert_eq!(canonizar(a, " "), canonizar(b, " "), "{a} y {b}");
        }
        for (a, b) in [("H", "h"), ("<M-j>", "<M-J>"), ("<leader>q", "<leader>Q"), ("gg", "G"), ("<C-/>", "<C-_>")] {
            assert_ne!(canonizar(a, " "), canonizar(b, " "), "{a} y {b}");
        }
        assert_eq!(canonizar("<leader>w", ","), ",w");
        assert_eq!(canonizar("a < b", " "), "a<space><lt><space>b");
    }

    #[test]
    fn diccionario_al_dia() {
        let informe = comparar(&interpretar(DICCIONARIO).unwrap(), &volcado(al_dia()));
        assert!(!informe.hay_hallazgos(), "{informe:?}");
        assert_eq!(informe.comprobadas, 4);
        assert!(redactar(&informe).contains("está al día"));
    }

    #[test]
    fn atajo_desaparecido() {
        let mapeos = al_dia().into_iter().filter(|m| m.lhs != " ac").collect();
        let informe = comparar(&interpretar(DICCIONARIO).unwrap(), &volcado(mapeos));
        assert_eq!(informe.desaparecidos.len(), 1);
        assert_eq!(informe.desaparecidos[0].nvim, "<leader>ac");
        assert!(informe.hay_hallazgos());
        assert!(redactar(&informe).contains("Ya no existen en Neovim (1)"));
    }

    #[test]
    fn atajo_que_cambio_de_funcion() {
        let mut mapeos = al_dia();
        mapeos[1].desc = "Copilot Chat".into();
        let informe = comparar(&interpretar(DICCIONARIO).unwrap(), &volcado(mapeos));
        assert_eq!(informe.cambiados.len(), 1);
        let h = &informe.cambiados[0];
        assert_eq!((h.nvim.as_str(), h.accion.as_str()), ("<leader>ac", "Abrir o cerrar Claude Code"));
        assert_eq!(h.actual, ["Copilot Chat"]);
        let texto = redactar(&informe);
        assert!(texto.contains("<leader> ac") && texto.contains("«Copilot Chat»") && texto.contains("«Toggle Claude»"), "{texto}");
    }

    #[test]
    fn vale_la_descripcion_de_cualquier_modo() {
        let mut mapeos = al_dia();
        mapeos.push(Mapeo { modo: "v".into(), ..lazy(" ac", "Otra cosa en visual") });
        assert!(!comparar(&interpretar(DICCIONARIO).unwrap(), &volcado(mapeos)).hay_hallazgos());
    }

    #[test]
    fn atajo_propio_sin_entrada() {
        let mut mapeos = al_dia();
        mapeos.push(propio("tw"));
        mapeos.push(Mapeo { modo: "v".into(), ..propio("tw") });
        let informe = comparar(&interpretar(DICCIONARIO).unwrap(), &volcado(mapeos));
        assert_eq!(informe.faltantes.len(), 1, "una vez, aunque esté en varios modos");
        assert_eq!(informe.faltantes[0].nvim, "tw");
    }

    #[test]
    fn no_son_faltantes_los_mapeos_ajenos_sin_origen_o_que_no_hacen_nada() {
        let mut mapeos = al_dia();
        mapeos.push(lazy(" xx", "Diagnostics (Trouble)"));
        mapeos.push(mapeo("zz9", "", ""));
        mapeos.push(Mapeo { nop: true, ..propio("<LeftMouse>") });
        mapeos.push(propio("<Plug>(algo)"));
        mapeos.push(mapeo("q1", "", "/Users/ana/.config/nvim-otro/init.lua"));
        assert!(!comparar(&interpretar(DICCIONARIO).unwrap(), &volcado(mapeos)).hay_hallazgos());
    }

    #[test]
    fn el_vim_de_serie_queda_fuera() {
        let informe = comparar(&interpretar(DICCIONARIO).unwrap(), &volcado(al_dia()));
        let todo = format!("{informe:?}");
        assert!(!todo.contains("\"gg\""));
    }

    #[test]
    fn una_entrada_con_mapeo_desactivado_no_se_comprueba_pero_cubre_sus_teclas() {
        let texto = format!("{DICCIONARIO}\n[[atajo]]\ngrupo='P'\nteclas='tw'\naccion='Cerrar pestaña'\nnvim=['tw']\nmapeo=false\n");
        let mut mapeos = al_dia();
        mapeos.push(propio("tw"));
        let informe = comparar(&interpretar(&texto).unwrap(), &volcado(mapeos.clone()));
        assert!(!informe.hay_hallazgos());
        mapeos.pop();
        assert!(!comparar(&interpretar(&texto).unwrap(), &volcado(mapeos)).hay_hallazgos());
    }

    #[test]
    fn sin_descripcion_registrada_solo_informa() {
        let texto = "[[atajo]]\ngrupo='V'\nteclas='<leader> e'\naccion='Explorador'\nnvim=['<leader>e']\n";
        let mapeos = vec![lazy(" e", "Explorer Snacks (root dir)")];
        let informe = comparar(&interpretar(texto).unwrap(), &volcado(mapeos));
        assert!(!informe.hay_hallazgos());
        assert_eq!(informe.sin_descripcion.len(), 1);
        assert!(redactar(&informe).contains("«Explorer Snacks (root dir)»"));
    }

    #[test]
    fn extrae_el_volcado_de_entre_otros_mensajes() {
        let salida = format!(
            "aviso de un plugin\n{MARCA_INICIO}{{\"lider\":\" \",\"config\":\"{CONFIG}\",\"mapeos\":[{{\"modo\":\"n\",\"lhs\":\"ss\",\"desc\":\"\",\"origen\":\"\",\"nop\":false}}]}}{MARCA_FIN}\nmás ruido"
        );
        let v = extraer_volcado(&salida).unwrap();
        assert_eq!((v.lider.as_str(), v.mapeos.len()), (" ", 1));
        assert!(extraer_volcado("nada").is_err());
        assert!(extraer_volcado(&format!("{MARCA_INICIO}{{\"lider\"")).is_err());
    }
}
