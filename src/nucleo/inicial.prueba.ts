// Solo para pruebas: lee las listas iniciales (src-tauri/recursos/atajos.toml y
// shell.toml) sin depender de un parser de TOML. Vale porque esos archivos solo
// usan cadenas entre comillas dobles, listas de cadenas y booleanos, que
// también son JSON.
import { readFileSync } from "node:fs";
import type { Atajo } from "./tipos";

export function leerDiccionarioInicial(): Atajo[] {
  return leerInicial("atajos.toml");
}

export function leerShellInicial(): Atajo[] {
  return leerInicial("shell.toml");
}

function leerInicial(archivo: string): Atajo[] {
  const texto = readFileSync(new URL(`../../src-tauri/recursos/${archivo}`, import.meta.url), "utf8");
  const atajos: Atajo[] = [];
  let actual: Record<string, unknown> | null = null;
  for (const linea of texto.split("\n")) {
    if (linea.trim() === "" || linea.startsWith("#")) continue;
    if (linea.trim() === "[[atajo]]") {
      actual = { claves: [], propio: false };
      atajos.push(actual as unknown as Atajo);
      continue;
    }
    const partes = /^(\w+)\s*=\s*(.+)$/.exec(linea);
    if (!partes || !actual) throw new Error(`Línea no reconocida: ${linea}`);
    actual[partes[1]!] = JSON.parse(partes[2]!);
  }
  return atajos;
}
