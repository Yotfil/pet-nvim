/** Una entrada del diccionario, tal como llega de Rust. */
export interface Atajo {
  grupo: string;
  teclas: string;
  accion: string;
  claves: string[];
  /** Atajo propio del usuario (★). */
  propio: boolean;
}

/** Una lista del menú de la caja (los atajos de Neovim, los comandos del shell). */
export interface Lista {
  nombre: string;
  /** Última versión válida de las entradas, en el orden del archivo. */
  entradas: Atajo[];
  /** Problema del archivo actual, con su ubicación, o `null`. */
  error: string | null;
}

export interface Diccionario {
  /** Las listas, en el orden del menú. */
  listas: Lista[];
}
