// Motor de frases. Módulo puro: recibe el disparador, la hora y su estado, y
// decide si la mascota habla y qué dice. Así el espaciado y el silencio se
// prueban con un reloj falso.

export const DISPARADORES = ["inicio-jornada", "mediodia", "tarde", "sin-pausa", "sin-resultado", "clic"] as const;
export type Disparador = (typeof DISPARADORES)[number];

/** Responden a una acción directa del usuario: no cuentan para el intervalo. */
const DIRECTOS: readonly Disparador[] = ["sin-resultado", "clic"];

/** Tiempo mínimo entre dos frases espontáneas. */
export const INTERVALO_ESPONTANEAS_MS = 20 * 60 * 1000;

export type Frases = Record<Disparador, string[]>;

export interface EstadoFrases {
  /** Cuándo se dijo la última frase espontánea (ms), o `null`. */
  ultimaEspontanea: number | null;
  /** Última frase dicha, para no repetirla. */
  ultimaFrase: string | null;
}

export interface Decision {
  /** La frase que hay que decir, o `null` si la mascota calla. */
  frase: string | null;
  estado: EstadoFrases;
}

export function estadoInicial(): EstadoFrases {
  return { ultimaEspontanea: null, ultimaFrase: null };
}

export function esDisparador(valor: unknown): valor is Disparador {
  return typeof valor === "string" && (DISPARADORES as readonly string[]).includes(valor);
}

/**
 * @param ahora          instante actual, en ms
 * @param silencioHasta  instante hasta el que está silenciada, o `null`
 * @param azar           número en [0, 1), inyectable en las pruebas
 */
export function decidir(
  disparador: Disparador,
  ahora: number,
  silencioHasta: number | null,
  estado: EstadoFrases,
  frases: Frases,
  azar: () => number = Math.random,
): Decision {
  const callar: Decision = { frase: null, estado };

  // Silenciada: ni espontáneas ni respuestas a acciones directas.
  if (silencioHasta !== null && ahora < silencioHasta) return callar;

  const espontanea = !DIRECTOS.includes(disparador);
  if (
    espontanea &&
    estado.ultimaEspontanea !== null &&
    ahora - estado.ultimaEspontanea < INTERVALO_ESPONTANEAS_MS
  ) {
    // Demasiado pronto: se descarta, no se guarda para después.
    return callar;
  }

  const lista = frases[disparador] ?? [];
  const candidatas = lista.length > 1 ? lista.filter((frase) => frase !== estado.ultimaFrase) : lista;
  if (candidatas.length === 0) return callar;
  const frase = candidatas[Math.min(Math.floor(azar() * candidatas.length), candidatas.length - 1)]!;

  return {
    frase,
    estado: {
      ultimaEspontanea: espontanea ? ahora : estado.ultimaEspontanea,
      ultimaFrase: frase,
    },
  };
}
