// Búsqueda de atajos. Módulo puro: no toca el DOM, ni Tauri, ni el reloj.
import type { Atajo } from "./tipos";

export interface Grupo {
  nombre: string;
  total: number;
}

export type Vista =
  | { tipo: "grupos"; grupos: Grupo[] }
  | { tipo: "resultados"; atajos: Atajo[]; grupo: string | null }
  | { tipo: "vacio" };

interface Preparada {
  atajo: Atajo;
  /** Acción, claves y teclas, normalizadas. */
  directo: string;
  /** Lo anterior más el nombre del grupo. */
  completo: string;
}

/** El diccionario con el texto de cada entrada ya normalizado. */
export interface Indice {
  entradas: Preparada[];
  grupos: Grupo[];
}

/** Consulta que, como la caja vacía, muestra la lista de grupos. */
const CONSULTA_GRUPOS = "comandos";

/** Minúsculas y sin tildes ni diéresis ("Navegación" → "navegacion"). */
export function normalizar(texto: string): string {
  return texto
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLowerCase();
}

/** Se calcula una vez cada vez que llega el diccionario. */
export function prepararIndice(atajos: readonly Atajo[]): Indice {
  const totales = new Map<string, number>();
  const entradas = atajos.map((atajo) => {
    totales.set(atajo.grupo, (totales.get(atajo.grupo) ?? 0) + 1);
    const directo = normalizar([atajo.accion, ...atajo.claves, atajo.teclas].join("\n"));
    return { atajo, directo, completo: `${directo}\n${normalizar(atajo.grupo)}` };
  });
  // Map conserva el orden de inserción: el de aparición en el archivo.
  const grupos = [...totales].map(([nombre, total]) => ({ nombre, total }));
  return { entradas, grupos };
}

/**
 * Qué mostrar para una consulta:
 *  - vacía o "comandos": la lista de grupos;
 *  - si no: las entradas donde aparecen todas las palabras, primero las que
 *    coinciden por acción, claves o teclas y después las que necesitan el
 *    nombre del grupo; dentro de cada bloque, en el orden del diccionario.
 */
export function buscar(consulta: string, indice: Indice): Vista {
  const palabras = normalizar(consulta).split(/\s+/).filter(Boolean);
  if (palabras.length === 0 || (palabras.length === 1 && palabras[0] === CONSULTA_GRUPOS)) {
    return { tipo: "grupos", grupos: indice.grupos };
  }

  const directas: Atajo[] = [];
  const porGrupo: Atajo[] = [];
  for (const entrada of indice.entradas) {
    if (palabras.every((palabra) => entrada.directo.includes(palabra))) {
      directas.push(entrada.atajo);
    } else if (palabras.every((palabra) => entrada.completo.includes(palabra))) {
      porGrupo.push(entrada.atajo);
    }
  }
  const atajos = [...directas, ...porGrupo];
  return atajos.length > 0 ? { tipo: "resultados", atajos, grupo: null } : { tipo: "vacio" };
}

/** Los atajos de un grupo elegido en la lista de grupos. */
export function verGrupo(nombre: string, indice: Indice): Vista {
  const atajos = indice.entradas.filter((e) => e.atajo.grupo === nombre).map((e) => e.atajo);
  return atajos.length > 0 ? { tipo: "resultados", atajos, grupo: nombre } : { tipo: "vacio" };
}
