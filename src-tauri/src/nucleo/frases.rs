//! Frases de la mascota (`frases.toml`): listas de texto por disparador.

use std::collections::BTreeMap;

/// Disparadores conocidos; los mismos que en `src/nucleo/frases.ts`.
pub const DISPARADORES: [&str; 6] = ["inicio-jornada", "mediodia", "tarde", "sin-pausa", "sin-resultado", "clic"];

const MAX_FRASES_POR_LISTA: usize = 100;
const MAX_CARACTERES: usize = 240;

pub type Frases = BTreeMap<String, Vec<String>>;

/// Interpreta `frases.toml`. Un disparador ausente o con la lista vacía toma
/// sus frases de `iniciales`. Si el archivo no es TOML válido o una lista no
/// es de textos, devuelve el error (y quien llama usa las iniciales).
pub fn interpretar(texto: &str, iniciales: &Frases) -> Result<Frases, String> {
    let tabla: toml::Table = texto.parse().map_err(|e: toml::de::Error| e.message().to_string())?;
    let mut frases = Frases::new();
    for disparador in DISPARADORES {
        let propias = match tabla.get(disparador) {
            None => Vec::new(),
            Some(toml::Value::Array(lista)) => {
                let mut limpias = Vec::new();
                for valor in lista {
                    let Some(frase) = valor.as_str() else {
                        return Err(format!("`{disparador}` debe ser una lista de textos"));
                    };
                    let frase: String = frase.split_whitespace().collect::<Vec<_>>().join(" ");
                    let frase: String = frase.chars().take(MAX_CARACTERES).collect();
                    if !frase.is_empty() && limpias.len() < MAX_FRASES_POR_LISTA {
                        limpias.push(frase);
                    }
                }
                limpias
            }
            Some(_) => return Err(format!("`{disparador}` debe ser una lista de textos")),
        };
        let lista = if propias.is_empty() {
            iniciales.get(disparador).cloned().unwrap_or_default()
        } else {
            propias
        };
        frases.insert(disparador.to_string(), lista);
    }
    Ok(frases)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn iniciales() -> Frases {
        DISPARADORES.iter().map(|d| (d.to_string(), vec![format!("inicial de {d}")])).collect()
    }

    #[test]
    fn lee_las_listas_y_completa_las_que_faltan() {
        let frases = interpretar("clic = [\"¡Guau!\", \"  Hola   perro \"]\nmediodia = []\n", &iniciales()).unwrap();
        assert_eq!(frases["clic"], ["¡Guau!", "Hola perro"]);
        assert_eq!(frases["mediodia"], ["inicial de mediodia"]);
        assert_eq!(frases["sin-pausa"], ["inicial de sin-pausa"]);
        assert_eq!(frases.len(), DISPARADORES.len());
    }

    #[test]
    fn un_archivo_que_no_es_valido_es_un_error() {
        assert!(interpretar("clic = [\"sin cerrar\n", &iniciales()).is_err());
        assert!(interpretar("clic = \"no es una lista\"\n", &iniciales()).is_err());
        assert!(interpretar("clic = [1, 2]\n", &iniciales()).is_err());
    }

    #[test]
    fn acota_el_tamano() {
        let muchas: Vec<String> = (0..500).map(|i| format!("\"{}{i}\"", "x".repeat(1000))).collect();
        let frases = interpretar(&format!("clic = [{}]", muchas.join(",")), &iniciales()).unwrap();
        assert_eq!(frases["clic"].len(), MAX_FRASES_POR_LISTA);
        assert!(frases["clic"].iter().all(|f| f.chars().count() == MAX_CARACTERES));
    }

    #[test]
    fn ignora_claves_que_no_son_disparadores() {
        let frases = interpretar("otra = [\"x\"]\n", &iniciales()).unwrap();
        assert!(!frases.contains_key("otra"));
    }
}
