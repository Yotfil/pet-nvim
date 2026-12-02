import { describe, expect, it } from "vitest";
import { decidir, esDisparador, estadoInicial, INTERVALO_ESPONTANEAS_MS, type EstadoFrases, type Frases } from "./frases";

const FRASES: Frases = {
  "inicio-jornada": ["Buenos días"],
  mediodia: ["A comer", "Hora del almuerzo"],
  tarde: ["Ya es tarde"],
  "sin-pausa": ["Estira las patas", "Descansa un poco", "Levántate"],
  "sin-resultado": ["Ni idea", "Eso no lo tengo"],
  clic: ["Guau"],
};
const MIN = 60 * 1000;
const T0 = 1_000_000_000;
const primero = (): number => 0;

/** Reloj falso: ejecuta una secuencia de disparadores con sus instantes. */
function simular(pasos: Array<[disparador: Parameters<typeof decidir>[0], minuto: number, silencioHasta?: number | null]>) {
  let estado: EstadoFrases = estadoInicial();
  return pasos.map(([disparador, minuto, silencioHasta]) => {
    const decision = decidir(disparador, T0 + minuto * MIN, silencioHasta ?? null, estado, FRASES, primero);
    estado = decision.estado;
    return decision.frase;
  });
}

describe("frases reactivas", () => {
  it("dice una frase de la lista del disparador", () => {
    expect(simular([["sin-pausa", 0]])).toEqual(["Estira las patas"]);
    expect(simular([["sin-resultado", 0]])).toEqual(["Ni idea"]);
  });

  it("no repite la última frase usada", () => {
    expect(simular([["sin-resultado", 0], ["sin-resultado", 1], ["sin-resultado", 2]])).toEqual([
      "Ni idea",
      "Eso no lo tengo",
      "Ni idea",
    ]);
  });

  it("con una sola frase en la lista la repite, que es mejor que callar", () => {
    expect(simular([["clic", 0], ["clic", 1]])).toEqual(["Guau", "Guau"]);
  });

  it("elige según el azar entre las candidatas", () => {
    const decision = decidir("sin-pausa", T0, null, estadoInicial(), FRASES, () => 0.99);
    expect(decision.frase).toBe("Levántate");
  });

  it("con una lista vacía calla", () => {
    const sinFrases = { ...FRASES, clic: [] };
    expect(decidir("clic", T0, null, estadoInicial(), sinFrases).frase).toBeNull();
  });
});

describe("frases espaciadas", () => {
  it("descarta un disparador espontáneo si la última fue hace menos de 20 minutos", () => {
    expect(simular([["sin-pausa", 0], ["mediodia", 5]])).toEqual(["Estira las patas", null]);
  });

  it("el disparador descartado no se acumula: no sale más tarde", () => {
    expect(simular([["sin-pausa", 0], ["mediodia", 5], ["tarde", 21]])).toEqual([
      "Estira las patas",
      null,
      "Ya es tarde",
    ]);
  });

  it("el descarte no reinicia el intervalo", () => {
    // Si el descarte del minuto 19 contara, el del minuto 20 también se descartaría.
    expect(simular([["sin-pausa", 0], ["mediodia", 19], ["tarde", 20]])).toEqual(["Estira las patas", null, "Ya es tarde"]);
  });

  it("a los 20 minutos justos ya puede hablar", () => {
    const estado: EstadoFrases = { ultimaEspontanea: T0, ultimaFrase: null };
    expect(decidir("tarde", T0 + INTERVALO_ESPONTANEAS_MS - 1, null, estado, FRASES).frase).toBeNull();
    expect(decidir("tarde", T0 + INTERVALO_ESPONTANEAS_MS, null, estado, FRASES).frase).toBe("Ya es tarde");
  });

  it("una reacción directa habla aunque haya una espontánea reciente", () => {
    expect(simular([["sin-pausa", 0], ["sin-resultado", 5], ["clic", 6]])).toEqual(["Estira las patas", "Ni idea", "Guau"]);
  });

  it("las reacciones directas no cuentan para el intervalo", () => {
    expect(simular([["clic", 0], ["sin-resultado", 1], ["mediodia", 2]])).toEqual(["Guau", "Ni idea", "A comer"]);
  });
});

describe("silencio", () => {
  it("silenciada no dice frases espontáneas ni responde a acciones directas", () => {
    const hasta = T0 + 60 * MIN;
    expect(simular([["sin-pausa", 0, hasta], ["sin-resultado", 1, hasta], ["clic", 2, hasta]])).toEqual([null, null, null]);
  });

  it("al terminar el silencio vuelve a hablar", () => {
    const hasta = T0 + 60 * MIN;
    expect(simular([["mediodia", 59, hasta], ["mediodia", 60, hasta]])).toEqual([null, "A comer"]);
  });

  it("lo que salta durante el silencio no cuenta para el intervalo", () => {
    const hasta = T0 + 10 * MIN;
    expect(simular([["sin-pausa", 5, hasta], ["mediodia", 11, hasta]])).toEqual([null, "A comer"]);
  });
});

describe("esDisparador", () => {
  it("solo acepta los disparadores conocidos", () => {
    expect(esDisparador("mediodia")).toBe(true);
    expect(esDisparador("otro")).toBe(false);
    expect(esDisparador(7)).toBe(false);
  });
});
