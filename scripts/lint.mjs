// Reglas propias de seguridad sobre el código de la interfaz (src/):
//  - el contenido se pinta siempre como texto (nada de innerHTML y similares);
//  - no se ejecuta código a partir de texto;
//  - no se usa el almacenamiento del navegador (el estado va por Rust);
//  - solo src/puente.ts habla con Tauri.
// Uso: node scripts/lint.mjs [carpeta]   (por defecto, src)
import { readdirSync, readFileSync } from "node:fs";
import { join, relative, sep } from "node:path";

const REGLAS = [
  [/\b(innerHTML|outerHTML)\b/, "pinta con textContent, no con HTML"],
  [/\binsertAdjacentHTML\b|\bdocument\.write(ln)?\b|\bsetHTMLUnsafe\b|\bcreateContextualFragment\b|\bDOMParser\b/, "no se interpreta texto como HTML"],
  [/\beval\s*\(|\bnew\s+Function\b|\bset(Timeout|Interval)\s*\(\s*["'`]/, "no se ejecuta código a partir de texto"],
  [/\b(localStorage|sessionStorage|indexedDB)\b|\bdocument\.cookie\b|\bcaches\./, "sin almacenamiento del navegador: el estado va por Rust"],
  [/\bfetch\s*\(|\bXMLHttpRequest\b|\bWebSocket\b|\bEventSource\b|\bsendBeacon\b/, "la interfaz no usa la red"],
];
const SOLO_PUENTE = /@tauri-apps\//;

function archivos(carpeta) {
  return readdirSync(carpeta, { withFileTypes: true }).flatMap((e) => {
    const ruta = join(carpeta, e.name);
    if (e.isDirectory()) return archivos(ruta);
    return /\.(ts|js|mjs|html)$/.test(e.name) && !/\.test\.ts$/.test(e.name) ? [ruta] : [];
  });
}

const raiz = process.argv[2] ?? "src";
const fallos = [];
for (const ruta of archivos(raiz)) {
  const esPuente = relative(raiz, ruta).split(sep).join("/") === "puente.ts";
  readFileSync(ruta, "utf8").split("\n").forEach((linea, i) => {
    const codigo = linea.replace(/^\s*(\/\/|\*|\/\*).*$/, "");
    for (const [patron, motivo] of REGLAS) {
      if (patron.test(codigo)) fallos.push(`${ruta}:${i + 1}: ${motivo}`);
    }
    if (!esPuente && SOLO_PUENTE.test(codigo)) {
      fallos.push(`${ruta}:${i + 1}: solo src/puente.ts puede importar Tauri`);
    }
  });
}

if (fallos.length > 0) {
  console.error(fallos.join("\n"));
  console.error(`\nlint: ${fallos.length} problema(s)`);
  process.exit(1);
}
console.log("lint: sin problemas");
