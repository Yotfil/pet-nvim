// Búsqueda de atajos. Módulo puro: no toca el DOM, ni Tauri, ni el reloj.
import type { Atajo, Lista } from "./tipos";

export interface Grupo {
  nombre: string;
  total: number;
}

/** Un atajo con el nombre de la lista de la que sale. */
export interface AtajoDeLista extends Atajo {
  lista: string;
}

export type Vista =
  | { tipo: "grupos"; grupos: Grupo[] }
  | { tipo: "resultados"; atajos: AtajoDeLista[]; grupo: string | null }
  | { tipo: "vacio" };

interface Preparada {
  atajo: AtajoDeLista;
  /** Posición de su lista en el menú. */
  lista: number;
  /** Acción, claves y teclas, normalizadas. */
  directo: string;
  /** Lo anterior más el nombre del grupo. */
  completo: string;
}

/** Las listas con el texto de cada entrada ya normalizado. */
export interface Indice {
  /** Las listas del menú, en su orden, cada una con sus grupos. */
  listas: { nombre: string; grupos: Grupo[] }[];
  /** Las entradas de todas las listas, seguidas. */
  entradas: Preparada[];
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

/** Se calcula una vez cada vez que llegan las listas. */
export function prepararIndice(listas: readonly Lista[]): Indice {
  const entradas: Preparada[] = [];
  const delMenu = listas.map((lista, posicion) => {
    const totales = new Map<string, number>();
    for (const atajo of lista.entradas) {
      totales.set(atajo.grupo, (totales.get(atajo.grupo) ?? 0) + 1);
      const directo = normalizar([atajo.accion, ...atajo.claves, atajo.teclas].join("\n"));
      entradas.push({
        atajo: { ...atajo, lista: lista.nombre },
        lista: posicion,
        directo,
        completo: `${directo}\n${normalizar(atajo.grupo)}`,
      });
    }
    // Map conserva el orden de inserción: el de aparición en el archivo.
    return { nombre: lista.nombre, grupos: [...totales].map(([nombre, total]) => ({ nombre, total })) };
  });
  return { listas: delMenu, entradas };
}

/**
 * Qué mostrar para una consulta. `activa` es la lista elegida en el menú.
 *  - vacía o "comandos": los grupos de la lista activa;
 *  - si no: las entradas de todas las listas donde aparecen todas las
 *    palabras. Primero las de la lista activa y después las de las demás; en
 *    cada lista, primero las que coinciden por acción, claves o teclas y
 *    después las que necesitan el nombre del grupo; dentro de cada bloque, en
 *    el orden del archivo.
 */
export function buscar(consulta: string, indice: Indice, activa = 0): Vista {
  const palabras = normalizar(consulta).split(/\s+/).filter(Boolean);
  if (palabras.length === 0 || (palabras.length === 1 && palabras[0] === CONSULTA_GRUPOS)) {
    return { tipo: "grupos", grupos: indice.listas[activa]?.grupos ?? [] };
  }

  const porLista = indice.listas.map(() => ({ directas: [] as AtajoDeLista[], porGrupo: [] as AtajoDeLista[] }));
  for (const entrada of indice.entradas) {
    const encontradas = porLista[entrada.lista];
    if (!encontradas) continue;
    if (palabras.every((palabra) => entrada.directo.includes(palabra))) {
      encontradas.directas.push(entrada.atajo);
    } else if (palabras.every((palabra) => entrada.completo.includes(palabra))) {
      encontradas.porGrupo.push(entrada.atajo);
    }
  }
  const atajos = [...porLista.filter((_, i) => i === activa), ...porLista.filter((_, i) => i !== activa)].flatMap(
    (encontradas) => [...encontradas.directas, ...encontradas.porGrupo],
  );
  return atajos.length > 0 ? { tipo: "resultados", atajos, grupo: null } : { tipo: "vacio" };
}

/** Los atajos de un grupo de la lista activa, elegido en la lista de grupos. */
export function verGrupo(nombre: string, indice: Indice, activa = 0): Vista {
  const atajos = indice.entradas
    .filter((e) => e.lista === activa && e.atajo.grupo === nombre)
    .map((e) => e.atajo);
  return atajos.length > 0 ? { tipo: "resultados", atajos, grupo: nombre } : { tipo: "vacio" };
}
