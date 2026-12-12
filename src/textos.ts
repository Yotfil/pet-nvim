// Todos los textos de la interfaz, en un solo sitio.
export const TEXTOS = {
  campoEtiqueta: "Buscar atajo o comando",
  menuEtiqueta: "Lista",
  campoAyuda: "Escribe para buscar · vacío: grupos",
  tituloGrupos: "Grupos",
  sinResultados: (consulta: string) => `Sin resultados para «${consulta}»`,
  sinEntradas: "El diccionario no tiene entradas.",
  errorDiccionario: (detalle: string) => `Hay un error en el diccionario — ${detalle}`,
  errorFrases: (detalle: string) => `Hay un problema con las frases — ${detalle}`,
  marcaPropio: "★",
  marcaPropioEtiqueta: "Atajo propio",
  /** Bajo cada resultado, cuando hay más de una lista: de cuál sale. */
  grupoDeLista: (lista: string, grupo: string) => `${lista} · ${grupo}`,
  pieGrupos: "↑ ↓ elegir · Enter abrir · Esc cerrar",
  pieResultados: "Esc cerrar",
  /** Se antepone al pie cuando las flechas ← → cambian de lista. */
  pieMenu: "← → lista",
  separadorPie: " · ",
  mascotaEtiqueta: "Mascota",
} as const;
