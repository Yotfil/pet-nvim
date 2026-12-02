// Genera los iconos de la app y de la bandeja a partir del tema activo, para
// que cambiar de personaje no deje el icono antiguo.
// Uso: node scripts/generar-iconos.mjs
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { codificarPng, leerSprites, pegar } from "./sprites.mjs";

const ICONOS = "src-tauri/icons";
/** Lo único que usa la app; `tauri icon` genera además iconos de tiendas y móviles. */
const NECESARIOS = ["32x32.png", "128x128.png", "128x128@2x.png", "icon.icns", "icon.ico", "icon.png"];

const activo = /from\s+"\.\/([\w-]+)"/.exec(readFileSync("src/temas/activo.ts", "utf8"))?.[1];
if (!activo) throw new Error("No se reconoce el tema activo en src/temas/activo.ts");
const carpeta = join("src/temas", activo);
const tema = JSON.parse(readFileSync(join(carpeta, "tema.json"), "utf8"));
const { ancho, alto } = tema.cuadro;
const cuadro = leerSprites(join(carpeta, "sprites.txt"), ancho, alto).estados.get("reposo")[0];

// Icono de la app: el primer cuadro de reposo, ampliado sin suavizar.
const LADO = 1024;
const escala = Math.floor((LADO * 0.9) / Math.max(ancho, alto));
const lienzo = new Uint8Array(LADO * LADO * 4);
pegar(lienzo, LADO, cuadro, ancho, alto, Math.floor((LADO - ancho * escala) / 2), Math.floor((LADO - alto * escala) / 2), escala);
const temporal = mkdtempSync(join(tmpdir(), "mascota-icono-"));
const origen = join(temporal, "icono.png");
writeFileSync(origen, codificarPng(lienzo, LADO, LADO));
execFileSync("pnpm", ["exec", "tauri", "icon", origen, "--output", ICONOS], { stdio: "ignore" });
rmSync(temporal, { recursive: true });
for (const nombre of readdirSync(ICONOS)) {
  if (!NECESARIOS.includes(nombre) && !nombre.startsWith("bandeja")) rmSync(join(ICONOS, nombre), { recursive: true });
}

// Iconos de la bandeja, al doble de tamaño para pantallas densas.
const doble = new Uint8Array(ancho * 2 * alto * 2 * 4);
pegar(doble, ancho * 2, cuadro, ancho, alto, 0, 0, 2);
writeFileSync(join(ICONOS, "bandeja.png"), codificarPng(doble, ancho * 2, alto * 2));

// Versión de un solo color para la barra de menús de macOS (se adapta sola al
// modo claro u oscuro): la silueta, con los tonos claros como huecos.
const silueta = new Uint8Array(doble.length);
for (let p = 0; p < doble.length; p += 4) {
  const luz = 0.299 * doble[p] + 0.587 * doble[p + 1] + 0.114 * doble[p + 2];
  silueta[p + 3] = doble[p + 3] > 0 && luz < 200 ? 255 : 0;
}
writeFileSync(join(ICONOS, "bandeja-plantilla.png"), codificarPng(silueta, ancho * 2, alto * 2));

console.log(`Iconos generados desde el tema «${activo}» en ${ICONOS}`);
