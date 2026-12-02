// Contrato entre la interfaz y un tema. Un tema es una carpeta de src/temas/
// con:
//   tema.css     valores de aspecto: todas las VARIABLES de abajo
//   tema.json    la hoja de sprites: tamaño de cuadro y cuadros por estado
//   sprites.txt  los píxeles, en texto (de ahí sale sprites.png: `pnpm sprites`)
//   index.ts     une lo anterior (copia el de otro tema)
// `pnpm test` comprueba cada tema contra este contrato.

/** Estados que todo tema debe dibujar. */
export const ESTADOS = ["reposo", "hablando", "contento", "dormido"] as const;
export type EstadoMascota = (typeof ESTADOS)[number];

export interface DatosEstado {
  /** Fila de la hoja de sprites (desde 0). */
  fila: number;
  /** Número de cuadros de la animación. */
  cuadros: number;
  /** Duración de un ciclo completo. */
  duracion_ms: number;
}

export interface Tema {
  nombre: string;
  cuadro: { ancho: number; alto: number };
  columnas: number;
  filas: number;
  estados: Record<EstadoMascota, DatosEstado>;
}

/** Variables CSS que la interfaz usa y que el tema debe definir. */
export const VARIABLES = [
  "--separacion",
  "--texto",
  "--texto-tenue",
  "--fuente",
  "--fuente-pequena",
  "--fuente-teclas",
  "--caja-ancho",
  "--caja-separacion",
  "--caja-relleno",
  "--caja-fondo",
  "--caja-borde",
  "--caja-radio",
  "--caja-sombra",
  "--campo-relleno",
  "--campo-borde",
  "--campo-radio",
  "--campo-fondo",
  "--aviso-relleno",
  "--aviso-fondo",
  "--aviso-texto",
  "--lista-alto-max",
  "--fila-relleno",
  "--fila-separacion",
  "--fila-radio",
  "--fila-seleccion",
  "--teclas-ancho",
  "--teclas-texto",
  "--propio",
  "--marca-separacion",
  "--bocadillo-ancho-max",
  "--bocadillo-relleno",
  "--bocadillo-fondo",
  "--bocadillo-borde",
  "--bocadillo-radio",
  "--bocadillo-sombra",
  "--mascota-ancho",
  "--mascota-alto",
  "--mascota-hoja",
] as const;

/** Variables que pone la propia interfaz (mascota.ts) a partir de tema.json. */
export const VARIABLES_DE_LA_INTERFAZ = ["--hoja-columnas", "--hoja-filas", "--fila", "--cuadro"] as const;

function esEnteroPositivo(valor: unknown): valor is number {
  return typeof valor === "number" && Number.isInteger(valor) && valor > 0;
}

/**
 * Comprueba un tema contra el contrato. Devuelve la lista de problemas (vacía
 * si cumple). `css` es el texto de tema.css.
 */
export function validarTema(datos: unknown, css: string): string[] {
  const problemas: string[] = [];
  const tema = datos as Partial<Tema> | null;
  if (typeof tema !== "object" || tema === null) return ["tema.json no es un objeto"];

  if (typeof tema.nombre !== "string" || tema.nombre === "") problemas.push("falta `nombre`");
  if (!esEnteroPositivo(tema.cuadro?.ancho) || !esEnteroPositivo(tema.cuadro?.alto)) {
    problemas.push("`cuadro` debe tener `ancho` y `alto` enteros positivos");
  }
  if (!esEnteroPositivo(tema.columnas) || !esEnteroPositivo(tema.filas)) {
    problemas.push("`columnas` y `filas` deben ser enteros positivos");
  }

  const estados = (tema.estados ?? {}) as Partial<Record<string, Partial<DatosEstado>>>;
  for (const estado of ESTADOS) {
    const e = estados[estado];
    if (!e) {
      problemas.push(`falta el estado «${estado}»`);
      continue;
    }
    if (!esEnteroPositivo(e.cuadros) || !esEnteroPositivo(e.duracion_ms)) {
      problemas.push(`«${estado}»: \`cuadros\` y \`duracion_ms\` deben ser enteros positivos`);
    }
    if (typeof e.fila !== "number" || !Number.isInteger(e.fila) || e.fila < 0) {
      problemas.push(`«${estado}»: \`fila\` debe ser un entero desde 0`);
    }
    if (esEnteroPositivo(tema.columnas) && esEnteroPositivo(e.cuadros) && e.cuadros > tema.columnas) {
      problemas.push(`«${estado}»: tiene más cuadros que columnas la hoja`);
    }
    if (esEnteroPositivo(tema.filas) && typeof e.fila === "number" && e.fila >= tema.filas) {
      problemas.push(`«${estado}»: su fila no existe en la hoja`);
    }
  }

  for (const variable of VARIABLES) {
    if (!new RegExp(`(^|[\\s;{])${variable}\\s*:`).test(css)) {
      problemas.push(`tema.css no define ${variable}`);
    }
  }
  return problemas;
}
