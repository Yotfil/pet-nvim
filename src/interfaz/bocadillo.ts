// Bocadillo de texto de la mascota: aparece, y se retira solo.
import { elemento } from "./dom";

/** Tiempo que permanece en pantalla (menos de 10 s). */
export const DURACION_BOCADILLO_MS = 6000;

export interface OpcionesBocadillo {
  /** Cambió lo que se ve (para ajustar la ventana). */
  alCambiarTamano(): void;
  /** Empezó (`true`) o terminó (`false`) de mostrarse. */
  alCambiar(visible: boolean): void;
}

export interface Bocadillo {
  decir(texto: string): void;
  callar(): void;
}

export function montarBocadillo(raiz: HTMLElement, opciones: OpcionesBocadillo): Bocadillo {
  const nodo = elemento("p", "bocadillo");
  nodo.setAttribute("role", "status");
  nodo.hidden = true;
  raiz.append(nodo);

  let temporizador: ReturnType<typeof setTimeout> | undefined;

  function callar(): void {
    clearTimeout(temporizador);
    if (nodo.hidden) return;
    nodo.hidden = true;
    nodo.textContent = "";
    opciones.alCambiar(false);
    opciones.alCambiarTamano();
  }

  return {
    decir(texto) {
      clearTimeout(temporizador);
      nodo.textContent = texto;
      nodo.hidden = false;
      opciones.alCambiar(true);
      opciones.alCambiarTamano();
      temporizador = setTimeout(callar, DURACION_BOCADILLO_MS);
    },
    callar,
  };
}
