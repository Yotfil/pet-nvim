// Mascota: pinta el estado que se le indica y emite clics y arrastres. El
// personaje (hoja de sprites, tamaño, cuadros por estado) lo pone el tema.
import type { EstadoMascota, Tema } from "../temas/contrato";
import { TEXTOS } from "../textos";
import { elemento } from "./dom";

export interface OpcionesMascota {
  alHacerClic(): void;
  /** El usuario empezó a arrastrarla. */
  alArrastrar(): void;
}

export interface Mascota {
  readonly nodo: HTMLElement;
  ponerEstado(estado: EstadoMascota): void;
  /** Oculta el personaje sin cambiar el sitio que ocupa. */
  ocultar(oculta: boolean): void;
}

/** Píxeles que hay que mover el ratón para que cuente como arrastre y no clic. */
const UMBRAL_ARRASTRE = 4;

export function montarMascota(raiz: HTMLElement, tema: Tema, opciones: OpcionesMascota): Mascota {
  const nodo = elemento("div", "mascota");
  nodo.setAttribute("role", "img");
  nodo.setAttribute("aria-label", TEXTOS.mascotaEtiqueta);
  const sprite = elemento("div", "mascota__sprite");
  sprite.style.setProperty("--hoja-columnas", String(tema.columnas));
  sprite.style.setProperty("--hoja-filas", String(tema.filas));
  nodo.append(sprite);
  raiz.append(nodo);

  // La animación avanza con un temporizador, un cuadro cada vez: en reposo
  // son un par de cambios por segundo, en lugar de redibujar cada fotograma.
  const sinMovimiento = window.matchMedia("(prefers-reduced-motion: reduce)");
  let estadoActual: EstadoMascota = "reposo";
  let oculta = false;
  let cuadro = 0;
  let temporizador: ReturnType<typeof setInterval> | undefined;

  function pintarCuadro(): void {
    sprite.style.setProperty("--cuadro", String(cuadro));
    nodo.dataset.cuadro = String(cuadro);
  }

  function animar(): void {
    clearInterval(temporizador);
    temporizador = undefined;
    const datos = tema.estados[estadoActual];
    cuadro = 0;
    sprite.style.setProperty("--fila", String(datos.fila));
    pintarCuadro();
    // Oculta, con un solo cuadro o con «reducir movimiento»: quieta y sin temporizador.
    if (oculta || datos.cuadros < 2 || sinMovimiento.matches) return;
    temporizador = setInterval(() => {
      cuadro = (cuadro + 1) % datos.cuadros;
      pintarCuadro();
    }, datos.duracion_ms / datos.cuadros);
  }

  function ponerEstado(estado: EstadoMascota): void {
    if (estado === estadoActual && nodo.dataset.estado === estado) return;
    estadoActual = estado;
    nodo.dataset.estado = estado;
    animar();
  }
  nodo.dataset.estado = "";
  ponerEstado("reposo");
  sinMovimiento.addEventListener("change", animar);

  let origen: { x: number; y: number } | null = null;

  nodo.addEventListener("mousedown", (evento) => {
    if (evento.button === 0) origen = { x: evento.screenX, y: evento.screenY };
  });
  nodo.addEventListener("mousemove", (evento) => {
    if (!origen || evento.buttons !== 1) return;
    const lejos =
      Math.abs(evento.screenX - origen.x) > UMBRAL_ARRASTRE || Math.abs(evento.screenY - origen.y) > UMBRAL_ARRASTRE;
    if (lejos) {
      origen = null;
      opciones.alArrastrar();
    }
  });
  nodo.addEventListener("mouseup", (evento) => {
    if (origen && evento.button === 0) opciones.alHacerClic();
    origen = null;
  });
  nodo.addEventListener("mouseleave", () => {
    origen = null;
  });

  return {
    nodo,
    ponerEstado,
    ocultar(ocultar) {
      if (ocultar === oculta) return;
      oculta = ocultar;
      nodo.classList.toggle("mascota--oculta", oculta);
      animar();
    },
  };
}
