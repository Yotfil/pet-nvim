// Caja de búsqueda: pinta lo que decide el núcleo (buscar.ts) y emite
// intenciones. No sabe de Tauri ni de colores.
import { buscar, prepararIndice, verGrupo, type AtajoDeLista, type Indice, type Vista } from "../nucleo/buscar";
import type { Diccionario } from "../nucleo/tipos";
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

  // Menú de listas (Neovim, Shell). Sus botones no reciben el foco: el
  // teclado sigue siempre en el campo y el menú se recorre con ← →.
  const menu = elemento("div", "menu");
  menu.setAttribute("role", "tablist");
  menu.setAttribute("aria-label", TEXTOS.menuEtiqueta);
  menu.hidden = true;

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

  caja.append(menu, campo, aviso, avisoFrases, titulo, lista, vacio, pie);
  raiz.append(caja);

  let indice: Indice = prepararIndice([]);
  let abierta = false;
  /** Lista elegida en el menú. Se conserva de una apertura a la siguiente. */
  let activa = 0;
  /** Grupo elegido en la lista de grupos, o `null` si manda lo escrito. */
  let grupoElegido: string | null = null;
  let vista: Vista = { tipo: "grupos", grupos: [] };
  let seleccion = 0;
  /** Última consulta anotada en esta apertura, para no repetirla. */
  let ultimaAnotada = "";

  function hayMenu(): boolean {
    return indice.listas.length > 1;
  }

  /** Las flechas ← → cambian de lista salvo que haya una búsqueda escrita:
   *  entonces mueven el cursor por el texto, como en cualquier campo. */
  function flechasCambianLista(): boolean {
    return hayMenu() && (grupoElegido !== null || campo.value.trim() === "");
  }

  function pintarMenu(): void {
    const botones = indice.listas.map((deMenu, posicion) => {
      const boton = elemento("button", "menu__opcion", deMenu.nombre);
      boton.type = "button";
      boton.tabIndex = -1;
      boton.setAttribute("role", "tab");
      boton.setAttribute("aria-selected", String(posicion === activa));
      boton.addEventListener("mousedown", (evento) => evento.preventDefault());
      boton.addEventListener("click", () => elegirLista(posicion));
      return boton;
    });
    menu.replaceChildren(...botones);
    menu.hidden = !hayMenu();
    caja.dataset.lista = indice.listas[activa]?.nombre ?? "";
  }

  function filaAtajo(atajo: AtajoDeLista, mostrarGrupo: boolean): HTMLLIElement {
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
    if (mostrarGrupo) {
      const grupo = hayMenu() ? TEXTOS.grupoDeLista(atajo.lista, atajo.grupo) : atajo.grupo;
      fila.append(elemento("span", "resultado__grupo", grupo));
    }
    return fila;
  }

  function pintar(): void {
    const filas: HTMLLIElement[] = [];
    titulo.hidden = true;
    vacio.hidden = true;
    let textoPie: string = TEXTOS.pieResultados;

    if (vista.tipo === "grupos") {
      if (vista.grupos.length === 0) {
        vacio.textContent = TEXTOS.sinEntradas;
        vacio.hidden = false;
      } else {
        titulo.textContent = TEXTOS.tituloGrupos;
        titulo.hidden = false;
        textoPie = TEXTOS.pieGrupos;
      }
      for (const grupo of vista.grupos) {
        const fila = elemento("li", "grupo");
        fila.setAttribute("role", "option");
        fila.append(
          elemento("span", "grupo__nombre", grupo.nombre),
          elemento("span", "grupo__total", String(grupo.total)),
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

    pie.textContent = flechasCambianLista() ? TEXTOS.pieMenu + TEXTOS.separadorPie + textoPie : textoPie;
    seleccion = Math.min(seleccion, Math.max(filas.length - 1, 0));
    filas.forEach((fila, i) => fila.setAttribute("aria-selected", String(i === seleccion)));
    lista.replaceChildren(...filas);
    lista.hidden = filas.length === 0;
    lista.scrollTop = 0;
    caja.dataset.vista = vista.tipo;
    opciones.alCambiarTamano();
  }

  function recalcular(): void {
    vista =
      grupoElegido !== null ? verGrupo(grupoElegido, indice, activa) : buscar(campo.value, indice, activa);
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

  /** Cambia de lista; el menú da la vuelta por los extremos. */
  function elegirLista(posicion: number): void {
    const total = indice.listas.length;
    if (total < 2) return;
    activa = (posicion + total) % total;
    // Viendo un grupo, se vuelve a los grupos de la lista nueva.
    if (grupoElegido !== null) {
      grupoElegido = null;
      campo.value = "";
    }
    pintarMenu();
    recalcular();
    campo.focus();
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
      case "ArrowLeft":
      case "ArrowRight":
        if (!flechasCambianLista()) break;
        evento.preventDefault();
        elegirLista(activa + (evento.key === "ArrowRight" ? 1 : -1));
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
      indice = prepararIndice(diccionario.listas);
      if (activa >= indice.listas.length) activa = 0;
      // Un aviso por cada lista cuyo archivo tiene un problema.
      const errores = diccionario.listas.flatMap((deMenu) => (deMenu.error === null ? [] : [deMenu.error]));
      aviso.hidden = errores.length === 0;
      aviso.textContent = errores.map(TEXTOS.errorDiccionario).join("\n");
      raiz.dataset.entradas = String(indice.entradas.length);
      pintarMenu();
      if (abierta) recalcular();
    },
    ponerAvisoFrases(detalle) {
      avisoFrases.hidden = detalle === null;
      avisoFrases.textContent = detalle === null ? "" : TEXTOS.errorFrases(detalle);
      if (abierta) opciones.alCambiarTamano();
    },
  };
}
