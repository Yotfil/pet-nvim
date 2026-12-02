// Único punto de contacto entre la interfaz y Rust. Las vistas no importan
// Tauri: usan la interfaz `Puente`, que también implementa un simulador
// (puente-simulado.ts) para abrir la interfaz en un navegador.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Frases } from "./nucleo/frases";
import type { Diccionario } from "./nucleo/tipos";

/** En qué esquina de la ventana queda la mascota. */
export interface Anclaje {
  horizontal: "derecha" | "izquierda";
  vertical: "abajo" | "arriba";
}

export interface Tamanos {
  /** Tamaño de todo lo visible (mascota más caja o bocadillo). */
  ancho: number;
  alto: number;
  mascotaAncho: number;
  mascotaAlto: number;
}

/** Lo que la interfaz necesita saber del estado de la app. */
export interface EstadoApp {
  /** Instante (ms desde 1970) hasta el que la mascota está silenciada, o `null`. */
  silencioHasta: number | null;
  /** La mascota está oculta desde el menú. */
  oculta: boolean;
  /** Problema con `frases.toml`, para mostrarlo en la caja, o `null`. */
  avisoFrases: string | null;
}

export interface Puente {
  obtenerFrases(): Promise<Frases>;
  obtenerEstado(): Promise<EstadoApp>;
  /** Cambió el silencio o si la mascota está oculta (menú del sistema). */
  alCambiarEstado(manejador: (estado: EstadoApp) => void): void;
  /** Rust avisa de un disparador de frase (hora del día, mucho rato sin pausa). */
  alDisparar(manejador: (disparador: string) => void): void;
  obtenerDiccionario(): Promise<Diccionario>;
  /** El archivo del diccionario cambió y Rust lo volvió a leer. */
  alCambiarDiccionario(manejador: (diccionario: Diccionario) => void): void;
  /** Rust avisa de que la caja debe mostrarse (atajo global). */
  alAbrirCaja(manejador: () => void): void;
  /** Rust avisa de que la caja se cerró (atajo global o `Esc`). */
  alCerrarCaja(manejador: () => void): void;
  /** Pide cerrar la caja y devolver el foco a la app anterior. */
  cerrarCaja(): Promise<void>;
  /** Anota una búsqueda sin resultado en el registro. */
  registrarSinResultado(consulta: string): Promise<void>;
  /** Ajusta la ventana a lo visible sin mover la mascota de su sitio. */
  ajustarVentana(tamanos: Tamanos): Promise<Anclaje>;
  /** Empieza a arrastrar la ventana con el ratón. */
  arrastrarVentana(): Promise<void>;
}

export function hayTauri(): boolean {
  return "__TAURI_INTERNALS__" in window;
}

export function crearPuenteTauri(): Puente {
  return {
    obtenerFrases: () => invoke<Frases>("obtener_frases"),
    obtenerEstado: () => invoke<EstadoApp>("obtener_estado"),
    alCambiarEstado(manejador) {
      void listen<EstadoApp>("estado-cambiado", (evento) => manejador(evento.payload));
    },
    alDisparar(manejador) {
      void listen<string>("disparador", (evento) => manejador(evento.payload));
    },
    obtenerDiccionario: () => invoke<Diccionario>("obtener_diccionario"),
    alCambiarDiccionario(manejador) {
      void listen<Diccionario>("diccionario-cambiado", (evento) => manejador(evento.payload));
    },
    alAbrirCaja(manejador) {
      void listen("caja-abierta", () => manejador());
    },
    alCerrarCaja(manejador) {
      void listen("caja-cerrada", () => manejador());
    },
    cerrarCaja: () => invoke("cerrar_caja"),
    registrarSinResultado: (consulta) => invoke("registrar_sin_resultado", { consulta }),
    ajustarVentana: (tamanos) => invoke<Anclaje>("ajustar_ventana", { ...tamanos }),
    arrastrarVentana: () => getCurrentWindow().startDragging(),
  };
}
