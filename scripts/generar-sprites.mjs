// Genera la hoja de sprites (sprites.png) de cada tema a partir de su
// definición en texto (sprites.txt) y de tema.json.
// Uso: node scripts/generar-sprites.mjs [tema…]   (sin argumentos: todos)
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { codificarPng, leerSprites, pegar } from "./sprites.mjs";

const TEMAS = "src/temas";
const pedidos = process.argv.slice(2);
const temas = pedidos.length > 0 ? pedidos : readdirSync(TEMAS).filter((n) => existsSync(join(TEMAS, n, "sprites.txt")));

for (const nombre of temas) {
  const carpeta = join(TEMAS, nombre);
  const tema = JSON.parse(readFileSync(join(carpeta, "tema.json"), "utf8"));
  const { ancho, alto } = tema.cuadro;
  const { estados } = leerSprites(join(carpeta, "sprites.txt"), ancho, alto);
  const hoja = new Uint8Array(tema.columnas * ancho * tema.filas * alto * 4);

  for (const [estado, datos] of Object.entries(tema.estados)) {
    const cuadros = estados.get(estado);
    if (!cuadros) throw new Error(`${nombre}: sprites.txt no define el estado «${estado}»`);
    if (cuadros.length !== datos.cuadros) {
      throw new Error(`${nombre}: «${estado}» tiene ${cuadros.length} cuadros en sprites.txt y ${datos.cuadros} en tema.json`);
    }
    if (datos.cuadros > tema.columnas || datos.fila >= tema.filas) throw new Error(`${nombre}: «${estado}» no cabe en la hoja`);
    cuadros.forEach((cuadro, i) => pegar(hoja, tema.columnas * ancho, cuadro, ancho, alto, i * ancho, datos.fila * alto));
  }
  writeFileSync(join(carpeta, "sprites.png"), codificarPng(hoja, tema.columnas * ancho, tema.filas * alto));
  console.log(`${nombre}: sprites.png (${tema.columnas * ancho}×${tema.filas * alto})`);
}
