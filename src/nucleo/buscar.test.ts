import { describe, expect, it } from "vitest";
import { buscar, normalizar, prepararIndice, verGrupo, type Vista } from "./buscar";
import { leerDiccionarioInicial, leerShellInicial } from "./inicial.prueba";
import type { Atajo, Lista } from "./tipos";

function atajo(grupo: string, teclas: string, accion: string, claves: string[] = [], propio = false): Atajo {
  return { grupo, teclas, accion, claves, propio };
}

function lista(nombre: string, entradas: Atajo[]): Lista {
  return { nombre, entradas, error: null };
}

const NEOVIM = [
  atajo("Moverte entre ventanas", "<leader> e", "Abrir o cerrar el explorador de archivos", ["barra", "lateral", "ocultar"]),
  atajo("Archivos y búsqueda", "<leader> bd", "Cerrar el archivo actual", ["buffer"]),
  atajo("Guardar y salir", "<leader> w", "Guardar", ["salvar"], true),
  atajo("Pestañas", "te", "Nueva pestaña", ["tab"], true),
  atajo("Pestañas", "tw", "Cerrar pestaña", ["tab"], true),
  atajo("Navegación entre líneas", "j / k", "Bajar / subir una línea"),
  atajo("Navegación entre líneas", "gg", "Ir a la primera línea del archivo"),
  atajo("Navegación entre líneas", "G", "Ir a la última línea del archivo"),
  atajo("Edición", "Alt + j / Alt + k", "Mover la línea abajo / arriba", ["navegación rara entre líneas"]),
];
const SHELL = [
  atajo("Moverte por carpetas", "cd ..", "Subir a la carpeta de arriba", ["volver"]),
  atajo("Copiar, mover y borrar", "cp origen destino", "Copiar un archivo", ["duplicar"]),
  atajo("Copiar, mover y borrar", "rm archivo", "Borrar un archivo para siempre", ["eliminar"]),
  atajo("Edición", "tr a-z A-Z", "Cambiar unos caracteres por otros"),
];

/** Solo la lista de Neovim, como antes de que hubiera menú. */
const EJEMPLO = prepararIndice([lista("Neovim", NEOVIM)]);
/** Las dos listas del menú: Neovim (0) y Shell (1). */
const DOS = prepararIndice([lista("Neovim", NEOVIM), lista("Shell", SHELL)]);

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
    for (const vacio of [prepararIndice([]), prepararIndice([lista("Neovim", [])])]) {
      expect(buscar("", vacio)).toEqual({ tipo: "grupos", grupos: [] });
      expect(buscar("algo", vacio)).toEqual({ tipo: "vacio" });
    }
  });
});

describe("dos listas: Neovim y Shell", () => {
  function deLista(vista: Vista): string[] {
    if (vista.tipo !== "resultados") throw new Error(`Se esperaban resultados y hay: ${vista.tipo}`);
    return vista.atajos.map((a) => `${a.lista}: ${a.teclas}`);
  }

  it("la búsqueda mira en las dos, esté activa la que esté", () => {
    expect(deLista(buscar("archivo", DOS, 0))).toEqual([
      "Neovim: <leader> e",
      "Neovim: <leader> bd",
      "Neovim: gg",
      "Neovim: G",
      "Shell: cp origen destino",
      "Shell: rm archivo",
    ]);
    expect(deLista(buscar("eliminar", DOS, 0))).toEqual(["Shell: rm archivo"]);
    expect(deLista(buscar("pestaña", DOS, 1))).toEqual(["Neovim: te", "Neovim: tw"]);
  });

  it("pone primero los resultados de la lista activa", () => {
    expect(deLista(buscar("archivo", DOS, 1)).slice(0, 2)).toEqual(["Shell: cp origen destino", "Shell: rm archivo"]);
    expect(teclas(buscar("archivo", DOS, 1)).sort()).toEqual(teclas(buscar("archivo", DOS, 0)).sort());
  });

  it("dentro de cada lista, la coincidencia directa va antes que la que es solo por el grupo", () => {
    // «copiar» está en la acción de cp y solo en el grupo de rm.
    expect(deLista(buscar("copiar", DOS, 0))).toEqual(["Shell: cp origen destino", "Shell: rm archivo"]);
  });

  it("con la caja vacía muestra los grupos de la lista activa", () => {
    expect(buscar("", DOS, 0)).toEqual(buscar("", EJEMPLO));
    expect(buscar("comandos", DOS, 1)).toEqual({
      tipo: "grupos",
      grupos: [
        { nombre: "Moverte por carpetas", total: 1 },
        { nombre: "Copiar, mover y borrar", total: 2 },
        { nombre: "Edición", total: 1 },
      ],
    });
  });

  it("un grupo se abre en la lista activa, aunque la otra tenga uno con el mismo nombre", () => {
    expect(deLista(verGrupo("Edición", DOS, 0))).toEqual(["Neovim: Alt + j / Alt + k"]);
    expect(deLista(verGrupo("Edición", DOS, 1))).toEqual(["Shell: tr a-z A-Z"]);
    expect(verGrupo("Pestañas", DOS, 1)).toEqual({ tipo: "vacio" });
  });

  it("una lista que no existe no rompe nada", () => {
    expect(buscar("", DOS, 7)).toEqual({ tipo: "grupos", grupos: [] });
    expect(teclas(buscar("eliminar", DOS, 7))).toEqual(["rm archivo"]);
  });
});

describe("el diccionario inicial responde a los ejemplos del usuario", () => {
  const inicial = leerDiccionarioInicial();
  const indice = prepararIndice([lista("Neovim", inicial)]);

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

describe("la lista inicial del shell", () => {
  const shell = leerShellInicial();
  const indice = prepararIndice([lista("Neovim", leerDiccionarioInicial()), lista("Shell", shell)]);

  function comandos(consulta: string): string[] {
    const vista = buscar(consulta, indice, 1);
    if (vista.tipo !== "resultados") throw new Error(`«${consulta}» no devuelve nada`);
    return vista.atajos.filter((a) => a.lista === "Shell").map((a) => a.teclas);
  }

  it("todas las entradas tienen grupo, comando y acción", () => {
    expect(shell.length).toBeGreaterThanOrEqual(100);
    for (const a of shell) {
      expect(a.grupo && a.teclas && a.accion, JSON.stringify(a)).toBeTruthy();
    }
  });

  it("se encuentra por el comando y por lo que hace", () => {
    expect(comandos("grep")).toContain("grep -i palabra archivo");
    expect(comandos("borrar carpeta")).toEqual(expect.arrayContaining(["rm -r carpeta", "rmdir carpeta"]));
    expect(comandos("ordenar")[0]).toBe("sort archivo");
  });

  it("se encuentra por sinónimos que no están en la acción", () => {
    expect(comandos("renombrar")).toContain("mv viejo nuevo");
    expect(comandos("duplicar")).toContain("cp origen destino");
    expect(comandos("permission denied")).toContain("chmod +x archivo");
    expect(comandos("dónde estoy")).toContain("pwd");
    expect(comandos("pipe")).toContain("a | b");
    expect(comandos("mi ip")).toContain("ip a");
  });

  it("una misma consulta devuelve atajos de Neovim y comandos del shell", () => {
    const vista = buscar("copiar", indice, 0);
    if (vista.tipo !== "resultados") throw new Error("sin resultados");
    const listas = vista.atajos.map((a) => a.lista);
    expect(new Set(listas)).toEqual(new Set(["Neovim", "Shell"]));
    expect(listas.lastIndexOf("Neovim")).toBeLessThan(listas.indexOf("Shell"));
    expect(vista.atajos.map((a) => a.teclas)).toContain("cp origen destino");
  });
});
