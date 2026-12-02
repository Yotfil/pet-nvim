import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { ESTADOS, VARIABLES, VARIABLES_DE_LA_INTERFAZ, validarTema, type Tema } from "./contrato";

const CARPETA = "src/temas";
const temas = readdirSync(CARPETA).filter((nombre) => statSync(join(CARPETA, nombre)).isDirectory());

function leer(tema: string): { datos: Tema; css: string } {
  return {
    datos: JSON.parse(readFileSync(join(CARPETA, tema, "tema.json"), "utf8")) as Tema,
    css: readFileSync(join(CARPETA, tema, "tema.css"), "utf8"),
  };
}

/** Ancho y alto de un PNG, leídos de su cabecera. */
function medidasPng(ruta: string): { ancho: number; alto: number } {
  const datos = readFileSync(ruta);
  return { ancho: datos.readUInt32BE(16), alto: datos.readUInt32BE(20) };
}

describe("contrato de temas", () => {
  it("hay al menos el tema del perro y uno de ejemplo", () => {
    expect(temas).toEqual(expect.arrayContaining(["perro", "minimo"]));
  });

  describe.each(temas)("tema «%s»", (tema) => {
    it("cumple el contrato (estados y variables)", () => {
      const { datos, css } = leer(tema);
      expect(validarTema(datos, css)).toEqual([]);
    });

    it("su hoja de sprites existe y mide lo que dice tema.json", () => {
      const { datos } = leer(tema);
      const hoja = join(CARPETA, tema, "sprites.png");
      expect(existsSync(hoja)).toBe(true);
      expect(medidasPng(hoja)).toEqual({
        ancho: datos.columnas * datos.cuadro.ancho,
        alto: datos.filas * datos.cuadro.alto,
      });
    });

    it("no contiene lógica: solo tema.css, tema.json, los sprites y el index que los une", () => {
      const archivos = readdirSync(join(CARPETA, tema)).sort();
      expect(archivos).toEqual(["index.ts", "sprites.png", "sprites.txt", "tema.css", "tema.json"]);
      const indice = readFileSync(join(CARPETA, tema, "index.ts"), "utf8");
      expect(indice).toBe(readFileSync(join(CARPETA, "perro", "index.ts"), "utf8"));
    });

    it("no carga nada de fuera del paquete", () => {
      expect(leer(tema).css).not.toMatch(/https?:|\/\/|@import/);
    });
  });

  it("señala un tema al que le falta un estado", () => {
    const { datos, css } = leer("perro");
    for (const estado of ESTADOS) {
      const incompleto = structuredClone(datos) as { estados: Record<string, unknown> };
      delete incompleto.estados[estado];
      expect(validarTema(incompleto, css)).toContain(`falta el estado «${estado}»`);
    }
  });

  it("señala un tema al que le falta una variable", () => {
    const { datos, css } = leer("perro");
    const sinColor = css.replace(/--caja-fondo:[^;]+;/, "");
    expect(validarTema(datos, sinColor)).toEqual(["tema.css no define --caja-fondo"]);
  });

  it("señala cuadros que no caben en la hoja", () => {
    const { datos, css } = leer("perro");
    const malo = structuredClone(datos);
    malo.estados.reposo.cuadros = 99;
    malo.estados.dormido.fila = 9;
    expect(validarTema(malo, css)).toHaveLength(2);
  });
});

describe("la interfaz no tiene aspecto propio", () => {
  const estructura = readFileSync("src/interfaz/base.css", "utf8");

  it("toda variable que usa base.css está en el contrato", () => {
    const usadas = new Set([...estructura.matchAll(/var\((--[a-z-]+)/g)].map((m) => m[1]!));
    const conocidas = new Set<string>([...VARIABLES, ...VARIABLES_DE_LA_INTERFAZ]);
    expect([...usadas].filter((v) => !conocidas.has(v))).toEqual([]);
  });

  it("toda variable del contrato se usa", () => {
    expect(VARIABLES.filter((v) => !estructura.includes(`var(${v})`))).toEqual([]);
  });

  it("base.css no fija colores ni tipografías", () => {
    expect(estructura).not.toMatch(/#[0-9a-f]{3,8}\b|rgb\(|hsl\(|font-family/i);
  });

  it("el tema se elige en un único punto", () => {
    const fuentes = ["src/main.ts", ...readdirSync("src/interfaz").map((n) => join("src/interfaz", n))];
    for (const ruta of fuentes) {
      expect(readFileSync(ruta, "utf8"), ruta).not.toMatch(/temas\/(perro|minimo)/);
    }
    const activo = readFileSync(join(CARPETA, "activo.ts"), "utf8").split("\n").filter((l) => l && !l.startsWith("//"));
    expect(activo).toHaveLength(1);
  });
});
