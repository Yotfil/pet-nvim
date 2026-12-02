// Todos los textos de la interfaz, en un solo sitio.
export const TEXTOS = {
  campoEtiqueta: "Buscar atajo",
  campoAyuda: "Escribe para buscar · vacío: grupos",
  tituloGrupos: "Grupos",
  sinResultados: (consulta: string) => `Sin resultados para «${consulta}»`,
  sinEntradas: "El diccionario no tiene entradas.",
  errorDiccionario: (detalle: string) => `Hay un error en el diccionario — ${detalle}`,
  errorFrases: (detalle: string) => `Hay un problema con las frases — ${detalle}`,
  marcaPropio: "★",
  marcaPropioEtiqueta: "Atajo propio",
  totalAtajos: (total: number) => (total === 1 ? "1 atajo" : `${total} atajos`),
  pieGrupos: "↑ ↓ elegir · Enter abrir · Esc cerrar",
  pieResultados: "Esc cerrar",
  mascotaEtiqueta: "Mascota",
} as const;
