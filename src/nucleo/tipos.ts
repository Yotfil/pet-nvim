/** Una entrada del diccionario, tal como llega de Rust. */
export interface Atajo {
  grupo: string;
  teclas: string;
  accion: string;
  claves: string[];
  /** Atajo propio del usuario (★). */
  propio: boolean;
}

export interface Diccionario {
  /** Última versión válida de las entradas, en el orden del archivo. */
  entradas: Atajo[];
  /** Problema del archivo actual, con su ubicación, o `null`. */
  error: string | null;
}
