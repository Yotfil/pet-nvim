// Caja de búsqueda: pinta lo que decide el núcleo (buscar.ts) y emite
// intenciones. No sabe de Tauri ni de colores.
import { buscar, prepararIndice, verGrupo, type Indice, type Vista } from "../nucleo/buscar";
import type { Atajo, Diccionario } from "../nucleo/tipos";
import { TEXTOS } from "../textos";
import { elemento } from "./dom";

export interface OpcionesCaja {
  /** El usuario pide cerrar (`Esc`). */
  alPedirCierre(): void;
  /** Una consulta no vacía se quedó sin resultados al cerrar o pulsar `Enter`. */
  alQuedarSinResultado(consulta: string): void;
  /** Cambió lo que se ve (para ajustar la ventana). */
  alCambiarTamano(): void;
  /** Cambió el tipo de vista mientras se escribe (para la reacción de la mascota). */
  alBuscar(tipo: Vista["tipo"], consulta: string): void;
}

export interface Caja {
  abrir(): void;
  cerrar(): void;
  ponerDiccionario(diccionario: Diccionario): void;
  /** Problema con el archivo de frases (o `null`), para avisarlo junto al del diccionario. */
  ponerAvisoFrases(detalle: string | null): void;
}

export function montarCaja(raiz: HTMLElement, opciones: OpcionesCaja): Caja {
  const caja = elemento("section", "caja");
  caja.hidden = true;

  const campo = elemento("input", "caja__campo");
  campo.type = "text";
  campo.spellcheck = false;
  campo.autocomplete = "off";
  campo.setAttribute("autocorrect", "off");
  campo.setAttribute("autocapitalize", "off");
  campo.setAttribute("aria-label", TEXTOS.campoEtiqueta);
  campo.placeholder = TEXTOS.campoAyuda;

  const aviso = elemento("p", "caja__aviso");
  aviso.setAttribute("role", "alert");
  aviso.hidden = true;
  const avisoFrases = elemento("p", "caja__aviso");
  avisoFrases.setAttribute("role", "alert");
  avisoFrases.hidden = true;

  const titulo = elemento("p", "caja__titulo");
  const lista = elemento("ul", "caja__lista");
  lista.setAttribute("role", "listbox");
  const vacio = elemento("p", "caja__vacio");
  const pie = elemento("p", "caja__pie");

  caja.append(campo, aviso, avisoFrases, titulo, lista, vacio, pie);
  raiz.append(caja);

  let indice: Indice = prepararIndice([]);
  let abierta = false;
  /** Grupo elegido en la lista de grupos, o `null` si manda lo escrito. */
  let grupoElegido: string | null = null;
  let vista: Vista = { tipo: "grupos", grupos: [] };
  let seleccion = 0;
  /** Última consulta anotada en esta apertura, para no repetirla. */
  let ultimaAnotada = "";

  function filaAtajo(atajo: Atajo, mostrarGrupo: boolean): HTMLLIElement {
    const fila = elemento("li", atajo.propio ? "resultado resultado--propio" : "resultado");
    fila.setAttribute("role", "option");
    const teclas = elemento("span", "resultado__teclas", atajo.teclas);
    if (atajo.propio) {
      const marca = elemento("span", "resultado__marca", TEXTOS.marcaPropio);
      marca.title = TEXTOS.marcaPropioEtiqueta;
      marca.setAttribute("aria-label", TEXTOS.marcaPropioEtiqueta);
      teclas.prepend(marca);
    }
    fila.append(teclas, elemento("span", "resultado__accion", atajo.accion));
    if (mostrarGrupo) fila.append(elemento("span", "resultado__grupo", atajo.grupo));
    return fila;
  }

  function pintar(): void {
    const filas: HTMLLIElement[] = [];
    titulo.hidden = true;
    vacio.hidden = true;
    pie.textContent = TEXTOS.pieResultados;

    if (vista.tipo === "grupos") {
      if (vista.grupos.length === 0) {
        vacio.textContent = TEXTOS.sinEntradas;
        vacio.hidden = false;
      } else {
        titulo.textContent = TEXTOS.tituloGrupos;
        titulo.hidden = false;
        pie.textContent = TEXTOS.pieGrupos;
      }
      for (const grupo of vista.grupos) {
        const fila = elemento("li", "grupo");
        fila.setAttribute("role", "option");
        fila.append(
          elemento("span", "grupo__nombre", grupo.nombre),
          elemento("span", "grupo__total", TEXTOS.totalAtajos(grupo.total)),
        );
        fila.addEventListener("click", () => elegirGrupo(grupo.nombre));
        filas.push(fila);
      }
    } else if (vista.tipo === "resultados") {
      if (vista.grupo !== null) {
        titulo.textContent = vista.grupo;
        titulo.hidden = false;
      }
      const mostrarGrupo = vista.grupo === null;
      for (const atajo of vista.atajos) filas.push(filaAtajo(atajo, mostrarGrupo));
    } else {
      vacio.textContent = TEXTOS.sinResultados(campo.value.trim());
      vacio.hidden = false;
    }

    seleccion = Math.min(seleccion, Math.max(filas.length - 1, 0));
    filas.forEach((fila, i) => fila.setAttribute("aria-selected", String(i === seleccion)));
    lista.replaceChildren(...filas);
    lista.hidden = filas.length === 0;
    lista.scrollTop = 0;
    caja.dataset.vista = vista.tipo;
    opciones.alCambiarTamano();
  }

  function recalcular(): void {
    vista = grupoElegido !== null ? verGrupo(grupoElegido, indice) : buscar(campo.value, indice);
    seleccion = 0;
    pintar();
  }

  function elegirGrupo(nombre: string): void {
    grupoElegido = nombre;
    campo.value = nombre;
    campo.focus();
    campo.select();
    recalcular();
  }

  function moverSeleccion(paso: number): void {
    const filas = lista.children;
    if (filas.length === 0) return;
    filas[seleccion]?.setAttribute("aria-selected", "false");
    seleccion = (seleccion + paso + filas.length) % filas.length;
    const fila = filas[seleccion];
    fila?.setAttribute("aria-selected", "true");
    fila?.scrollIntoView({ block: "nearest" });
  }

  function anotarSiSinResultado(): void {
    const consulta = campo.value.trim();
    if (vista.tipo !== "vacio" || consulta === "" || consulta === ultimaAnotada) return;
    ultimaAnotada = consulta;
    opciones.alQuedarSinResultado(consulta);
  }

  campo.addEventListener("input", () => {
    grupoElegido = null;
    recalcular();
    opciones.alBuscar(vista.tipo, campo.value.trim());
  });

  campo.addEventListener("keydown", (evento) => {
    switch (evento.key) {
      case "Escape":
        evento.preventDefault();
        opciones.alPedirCierre();
        break;
      case "ArrowDown":
        evento.preventDefault();
        moverSeleccion(1);
        break;
      case "ArrowUp":
        evento.preventDefault();
        moverSeleccion(-1);
        break;
      case "Enter": {
        evento.preventDefault();
        const grupo = vista.tipo === "grupos" ? vista.grupos[seleccion] : undefined;
        if (grupo) elegirGrupo(grupo.nombre);
        else anotarSiSinResultado();
        break;
      }
    }
  });

  return {
    abrir() {
      abierta = true;
      campo.value = "";
      grupoElegido = null;
      ultimaAnotada = "";
      caja.hidden = false;
      recalcular();
      campo.focus();
    },
    cerrar() {
      if (abierta) anotarSiSinResultado();
      abierta = false;
      campo.value = "";
      grupoElegido = null;
      campo.blur();
      caja.hidden = true;
      opciones.alCambiarTamano();
    },
    ponerDiccionario(diccionario) {
      indice = prepararIndice(diccionario.entradas);
      aviso.hidden = diccionario.error === null;
      aviso.textContent = diccionario.error === null ? "" : TEXTOS.errorDiccionario(diccionario.error);
      raiz.dataset.entradas = String(diccionario.entradas.length);
      if (abierta) recalcular();
    },
    ponerAvisoFrases(detalle) {
      avisoFrases.hidden = detalle === null;
      avisoFrases.textContent = detalle === null ? "" : TEXTOS.errorFrases(detalle);
      if (abierta) opciones.alCambiarTamano();
    },
  };
}
