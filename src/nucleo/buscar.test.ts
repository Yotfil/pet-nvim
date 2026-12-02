import { describe, expect, it } from "vitest";
import { buscar, normalizar, prepararIndice, verGrupo, type Vista } from "./buscar";
import { leerDiccionarioInicial } from "./inicial.prueba";
import type { Atajo } from "./tipos";

function atajo(grupo: string, teclas: string, accion: string, claves: string[] = [], propio = false): Atajo {
  return { grupo, teclas, accion, claves, propio };
}

const EJEMPLO = prepararIndice([
  atajo("Moverte entre ventanas", "<leader> e", "Abrir o cerrar el explorador de archivos", ["barra", "lateral", "ocultar"]),
  atajo("Archivos y búsqueda", "<leader> bd", "Cerrar el archivo actual", ["buffer"]),
  atajo("Guardar y salir", "<leader> w", "Guardar", ["salvar"], true),
  atajo("Pestañas", "te", "Nueva pestaña", ["tab"], true),
  atajo("Pestañas", "tw", "Cerrar pestaña", ["tab"], true),
  atajo("Navegación entre líneas", "j / k", "Bajar / subir una línea"),
  atajo("Navegación entre líneas", "gg", "Ir a la primera línea del archivo"),
  atajo("Navegación entre líneas", "G", "Ir a la última línea del archivo"),
  atajo("Edición", "Alt + j / Alt + k", "Mover la línea abajo / arriba", ["navegación rara entre líneas"]),
]);

function teclas(vista: Vista): string[] {
  if (vista.tipo !== "resultados") throw new Error(`Se esperaban resultados y hay: ${vista.tipo}`);
  return vista.atajos.map((a) => a.teclas);
}

describe("normalizar", () => {
  it("quita tildes y mayúsculas", () => {
    expect(normalizar("NAVEGACIÓN entre Líneas, pingüino")).toBe("navegacion entre lineas, pinguino");
  });
});

describe("filtrar mientras se escribe", () => {
  it("encuentra por un sinónimo de las claves", () => {
    expect(teclas(buscar("ocultar barra", EJEMPLO))).toEqual(["<leader> e"]);
  });

  it("encuentra por tema: el nombre del grupo cuenta", () => {
    expect(teclas(buscar("Navegación entre líneas", EJEMPLO))).toEqual(
      expect.arrayContaining(["j / k", "gg", "G"]),
    );
  });

  it("ignora tildes y mayúsculas", () => {
    expect(buscar("NAVEGACION", EJEMPLO)).toEqual(buscar("navegación", EJEMPLO));
    expect(teclas(buscar("NAVEGACION", EJEMPLO)).length).toBeGreaterThan(0);
  });

  it("exige todas las palabras", () => {
    const resultado = teclas(buscar("cerrar pestaña", EJEMPLO));
    expect(resultado).toEqual(["tw"]);
    expect(resultado).not.toContain("<leader> bd");
  });

  it("cada palabra vale como fragmento", () => {
    expect(teclas(buscar("explor arch", EJEMPLO))).toEqual(["<leader> e"]);
  });

  it("también busca por las teclas", () => {
    expect(teclas(buscar("leader bd", EJEMPLO))).toEqual(["<leader> bd"]);
  });

  it("los espacios de más no cuentan", () => {
    expect(buscar("  cerrar   pestaña ", EJEMPLO)).toEqual(buscar("cerrar pestaña", EJEMPLO));
  });
});

describe("presentación de los resultados", () => {
  it("conserva la marca de atajo propio", () => {
    const vista = buscar("guardar", EJEMPLO);
    if (vista.tipo !== "resultados") throw new Error("sin resultados");
    expect(vista.atajos[0]).toMatchObject({ teclas: "<leader> w", accion: "Guardar", propio: true });
  });

  it("pone primero la coincidencia directa y después la que es solo por el grupo", () => {
    // "Alt + j" coincide por sus claves; va antes aunque está después en el archivo.
    expect(teclas(buscar("navegación entre líneas", EJEMPLO))).toEqual(["Alt + j / Alt + k", "j / k", "gg", "G"]);
  });

  it("dentro de cada bloque conserva el orden del diccionario", () => {
    expect(teclas(buscar("pestaña", EJEMPLO))).toEqual(["te", "tw"]);
  });
});

describe("lista de grupos", () => {
  const grupos = [
    { nombre: "Moverte entre ventanas", total: 1 },
    { nombre: "Archivos y búsqueda", total: 1 },
    { nombre: "Guardar y salir", total: 1 },
    { nombre: "Pestañas", total: 2 },
    { nombre: "Navegación entre líneas", total: 3 },
    { nombre: "Edición", total: 1 },
  ];

  it("con la caja vacía muestra solo los grupos, con su número de atajos", () => {
    expect(buscar("", EJEMPLO)).toEqual({ tipo: "grupos", grupos });
    expect(buscar("   ", EJEMPLO)).toEqual({ tipo: "grupos", grupos });
  });

  it("con «comandos» muestra los grupos y ningún atajo", () => {
    expect(buscar("comandos", EJEMPLO)).toEqual({ tipo: "grupos", grupos });
    expect(buscar("Comandos ", EJEMPLO).tipo).toBe("grupos");
  });

  it("al elegir un grupo muestra sus atajos", () => {
    const vista = verGrupo("Pestañas", EJEMPLO);
    expect(teclas(vista)).toEqual(["te", "tw"]);
    expect(vista).toMatchObject({ grupo: "Pestañas" });
  });
});

describe("búsqueda sin resultado", () => {
  it("lo dice con una vista propia", () => {
    expect(buscar("plegar código", EJEMPLO)).toEqual({ tipo: "vacio" });
  });

  it("con el diccionario vacío no hay grupos ni resultados", () => {
    const vacio = prepararIndice([]);
    expect(buscar("", vacio)).toEqual({ tipo: "grupos", grupos: [] });
    expect(buscar("algo", vacio)).toEqual({ tipo: "vacio" });
  });
});

describe("el diccionario inicial responde a los ejemplos del usuario", () => {
  const inicial = leerDiccionarioInicial();
  const indice = prepararIndice(inicial);

  it("tiene entre 250 y 300 entradas", () => {
    expect(inicial.length).toBeGreaterThanOrEqual(250);
    expect(inicial.length).toBeLessThanOrEqual(300);
  });

  it("«github» devuelve issues, pull requests y abrir en GitHub", () => {
    expect(teclas(buscar("github", indice))).toEqual(
      expect.arrayContaining(["<leader> gi / <leader> gI", "<leader> gp / <leader> gP", "<leader> gB"]),
    );
  });

  it("«barra de estado» devuelve cómo mostrarla y ocultarla", () => {
    expect(teclas(buscar("barra de estado", indice))).toEqual(
      expect.arrayContaining([":set laststatus=3", ":set laststatus=0"]),
    );
  });

  it("«ocultar barra» devuelve el explorador de archivos", () => {
    const vista = buscar("ocultar barra", indice);
    if (vista.tipo !== "resultados") throw new Error("sin resultados");
    expect(vista.atajos[0]).toMatchObject({
      teclas: "<leader> e",
      accion: "Abrir o cerrar el explorador de archivos",
    });
  });

  it("«Navegación entre líneas» devuelve j / k, gg y G", () => {
    expect(teclas(buscar("Navegación entre líneas", indice))).toEqual(expect.arrayContaining(["j / k", "gg", "G"]));
  });

  it("«claude» devuelve abrir Claude Code y aceptar el diff", () => {
    const vista = buscar("claude", indice);
    if (vista.tipo !== "resultados") throw new Error("sin resultados");
    expect(vista.atajos).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ teclas: "<leader> ac", accion: "Abrir o cerrar Claude Code" }),
        expect.objectContaining({ teclas: "<leader> aa", accion: "Aceptar el diff de Claude Code" }),
      ]),
    );
  });

  it("«guardar» devuelve <leader> w marcado como propio", () => {
    const vista = buscar("guardar", indice);
    if (vista.tipo !== "resultados") throw new Error("sin resultados");
    expect(vista.atajos).toContainEqual(expect.objectContaining({ teclas: "<leader> w", propio: true }));
  });

  it("«cerrar pestaña» devuelve tw y no «Cerrar el archivo actual»", () => {
    const vista = buscar("cerrar pestaña", indice);
    if (vista.tipo !== "resultados") throw new Error("sin resultados");
    expect(vista.atajos.map((a) => a.accion)).toContain("Cerrar pestaña");
    expect(vista.atajos.map((a) => a.accion)).not.toContain("Cerrar el archivo actual");
  });

  it("todas las entradas tienen grupo, teclas y acción", () => {
    for (const a of inicial) {
      expect(a.grupo && a.teclas && a.accion, JSON.stringify(a)).toBeTruthy();
    }
  });
});
