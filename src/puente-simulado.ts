// Puente de mentira para trabajar el diseño en un navegador (`pnpm dev` y
// abrir http://127.0.0.1:1420): no hay Rust, la caja se abre sola y el
// diccionario es una muestra.
import type { Diccionario } from "./nucleo/tipos";
import type { Puente } from "./puente";

const MUESTRA: Diccionario = {
  listas: [
    {
      nombre: "Neovim",
      error: null,
      entradas: [
        { grupo: "Moverte entre ventanas", teclas: "<leader> e", accion: "Abrir o cerrar el explorador de archivos", claves: ["barra", "ocultar"], propio: false },
        { grupo: "Moverte entre ventanas", teclas: "ss / sv", accion: "Dividir la ventana en horizontal / vertical", claves: ["split"], propio: true },
        { grupo: "Guardar y salir", teclas: "<leader> w", accion: "Guardar", claves: ["salvar"], propio: true },
        { grupo: "Pestañas", teclas: "tw", accion: "Cerrar pestaña", claves: ["tab"], propio: true },
        { grupo: "Copiar y pegar", teclas: "yy", accion: "Copiar la línea", claves: ["yank"], propio: false },
        { grupo: "Navegación entre líneas", teclas: "gg", accion: "Ir a la primera línea del archivo", claves: ["inicio"], propio: false },
        { grupo: "Navegación entre líneas", teclas: "G", accion: "Ir a la última línea del archivo", claves: ["final"], propio: false },
      ],
    },
    {
      nombre: "Shell",
      error: null,
      entradas: [
        { grupo: "Moverte por carpetas", teclas: "pwd", accion: "Mostrar la ruta completa de la carpeta en la que estás", claves: ["dónde estoy"], propio: false },
        { grupo: "Moverte por carpetas", teclas: "cd ..", accion: "Subir a la carpeta de arriba", claves: ["volver"], propio: false },
        { grupo: "Copiar, mover y borrar", teclas: "cp origen destino", accion: "Copiar un archivo", claves: ["duplicar"], propio: false },
        { grupo: "Ordenar y contar", teclas: "sort archivo | uniq -c | sort -rn | head -n 3", accion: "Mostrar las 3 líneas más repetidas", claves: ["ranking"], propio: false },
        { grupo: "Web (curl)", teclas: "curl -s -o /dev/null -w '%{http_code}' URL", accion: "Mostrar solo el código de estado", claves: ["status"], propio: false },
      ],
    },
  ],
};

export function crearPuenteSimulado(): Puente {
  let abrir = (): void => {};
  let cerrar = (): void => {};
  return {
    obtenerFrases: () =>
      Promise.resolve({
        "inicio-jornada": ["¡Buenos días!"],
        mediodia: ["Hora de comer."],
        tarde: ["Ya va siendo hora de cerrar."],
        "sin-pausa": ["Estira las patas."],
        "sin-resultado": ["Eso no me lo sé."],
        clic: ["¡Guau!"],
      }),
    obtenerEstado: () => Promise.resolve({ silencioHasta: null, oculta: false, avisoFrases: null }),
    alCambiarEstado() {},
    alDisparar() {},
    obtenerDiccionario: () => Promise.resolve(MUESTRA),
    alCambiarDiccionario() {},
    alAbrirCaja(manejador) {
      abrir = manejador;
      setTimeout(() => abrir(), 300);
    },
    alCerrarCaja(manejador) {
      cerrar = manejador;
    },
    cerrarCaja() {
      cerrar();
      setTimeout(() => abrir(), 1500);
      return Promise.resolve();
    },
    registrarSinResultado(consulta) {
      console.info("Sin resultado:", consulta);
      return Promise.resolve();
    },
    ajustarVentana: () => Promise.resolve({ horizontal: "derecha", vertical: "abajo" }),
    arrastrarVentana: () => Promise.resolve(),
  };
}
