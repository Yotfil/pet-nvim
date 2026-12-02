// Solo para pruebas: lee el diccionario inicial (src-tauri/recursos/atajos.toml)
// sin depender de un parser de TOML. Vale porque ese archivo solo usa cadenas
// entre comillas dobles, listas de cadenas y booleanos, que también son JSON.
import { readFileSync } from "node:fs";
import type { Atajo } from "./tipos";

export function leerDiccionarioInicial(): Atajo[] {
  const texto = readFileSync(new URL("../../src-tauri/recursos/atajos.toml", import.meta.url), "utf8");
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
