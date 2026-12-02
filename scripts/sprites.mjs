// Lee la definición en texto de una hoja de sprites (sprites.txt) y escribe
// PNG. Sin dependencias: el PNG se codifica aquí mismo.
//
// Formato de sprites.txt:
//   # comentario
//   paleta
//   . transparente
//   a #2b2118
//   == reposo            ← empieza un estado (una fila de la hoja)
//   <alto líneas de ancho caracteres>   ← un cuadro
//   --                   ← separa cuadros del mismo estado
import { readFileSync } from "node:fs";
import { deflateSync } from "node:zlib";

/** @returns {{ estados: Map<string, Uint8Array[]> }} cuadros RGBA por estado */
export function leerSprites(ruta, ancho, alto) {
  const paleta = new Map();
  const estados = new Map();
  let cuadros = null;
  let filas = [];
  let enPaleta = false;

  const cerrarCuadro = (linea) => {
    if (filas.length === 0) return;
    if (filas.length !== alto) throw new Error(`${ruta}:${linea}: el cuadro tiene ${filas.length} filas y deben ser ${alto}`);
    const datos = new Uint8Array(ancho * alto * 4);
    filas.forEach((fila, y) => {
      [...fila].forEach((simbolo, x) => {
        const color = paleta.get(simbolo);
        if (color === undefined) throw new Error(`${ruta}: símbolo «${simbolo}» sin color en la paleta`);
        datos.set(color, (y * ancho + x) * 4);
      });
    });
    cuadros.push(datos);
    filas = [];
  };

  readFileSync(ruta, "utf8").split("\n").forEach((cruda, i) => {
    const linea = cruda.trimEnd();
    if (linea.startsWith("#") && !enPaleta && cuadros === null) return;
    if (linea === "") return;
    if (linea === "paleta") {
      enPaleta = true;
    } else if (linea.startsWith("== ")) {
      if (cuadros) cerrarCuadro(i + 1);
      enPaleta = false;
      cuadros = [];
      estados.set(linea.slice(3).trim(), cuadros);
    } else if (enPaleta) {
      const [simbolo, valor] = linea.split(/\s+/);
      if (valor === "transparente") paleta.set(simbolo, [0, 0, 0, 0]);
      else if (/^#[0-9a-f]{6}$/i.test(valor ?? "")) {
        paleta.set(simbolo, [1, 3, 5].map((p) => parseInt(valor.slice(p, p + 2), 16)).concat(255));
      } else throw new Error(`${ruta}:${i + 1}: color no reconocido`);
    } else if (linea === "--") {
      cerrarCuadro(i + 1);
    } else {
      if (cuadros === null) throw new Error(`${ruta}:${i + 1}: píxeles antes del primer estado`);
      if ([...linea].length !== ancho) throw new Error(`${ruta}:${i + 1}: la fila mide ${[...linea].length} y debe medir ${ancho}`);
      filas.push(linea);
    }
  });
  if (cuadros) cerrarCuadro("fin");
  return { estados };
}

const TABLA_CRC = Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});

function crc32(datos) {
  let c = 0xffffffff;
  for (const octeto of datos) c = TABLA_CRC[(c ^ octeto) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function trozo(tipo, datos) {
  const cabecera = Buffer.alloc(8);
  cabecera.writeUInt32BE(datos.length, 0);
  cabecera.write(tipo, 4, "ascii");
  const fin = Buffer.alloc(4);
  fin.writeUInt32BE(crc32(Buffer.concat([cabecera.subarray(4), datos])), 0);
  return Buffer.concat([cabecera, datos, fin]);
}

/** Codifica una imagen RGBA como PNG. */
export function codificarPng(rgba, ancho, alto) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(ancho, 0);
  ihdr.writeUInt32BE(alto, 4);
  ihdr.set([8, 6, 0, 0, 0], 8);
  const crudo = Buffer.alloc((ancho * 4 + 1) * alto);
  for (let y = 0; y < alto; y++) {
    crudo.set(rgba.subarray(y * ancho * 4, (y + 1) * ancho * 4), y * (ancho * 4 + 1) + 1);
  }
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    trozo("IHDR", ihdr),
    trozo("IDAT", deflateSync(crudo, { level: 9 })),
    trozo("IEND", Buffer.alloc(0)),
  ]);
}

/** Copia `origen` en `destino` en (x, y), ampliado `escala` veces sin suavizar. */
export function pegar(destino, anchoDestino, origen, anchoOrigen, altoOrigen, x, y, escala = 1) {
  for (let fy = 0; fy < altoOrigen * escala; fy++) {
    for (let fx = 0; fx < anchoOrigen * escala; fx++) {
      const desde = (Math.floor(fy / escala) * anchoOrigen + Math.floor(fx / escala)) * 4;
      destino.set(origen.subarray(desde, desde + 4), ((y + fy) * anchoDestino + x + fx) * 4);
    }
  }
}
