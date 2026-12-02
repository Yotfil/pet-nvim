// Composición de la interfaz: une las vistas, el núcleo y el puente.
import { montarBocadillo } from "./interfaz/bocadillo";
import { montarCaja } from "./interfaz/caja";
import { montarMascota } from "./interfaz/mascota";
import { decidir, esDisparador, estadoInicial, type Disparador, type Frases } from "./nucleo/frases";
import { crearPuenteTauri, hayTauri, type EstadoApp } from "./puente";
import { crearPuenteSimulado } from "./puente-simulado";
import { tema } from "./temas/activo";

/** Cuánto dura la cara de contento tras un clic. */
const REACCION_CLIC_MS = 1500;

const raiz = document.getElementById("raiz");
if (!raiz) throw new Error("Falta el elemento raíz");

const puente = hayTauri() ? crearPuenteTauri() : crearPuenteSimulado();

let frases: Frases | null = null;
let estadoFrases = estadoInicial();
let estadoApp: EstadoApp = { silencioHasta: null, oculta: false, avisoFrases: null };
let cajaAbierta = false;
let hayResultados = false;
let hablando = false;
let reaccionando = false;

// La ventana se ajusta a lo visible, como mucho una vez por fotograma.
let ajustePendiente = false;
function ajustarVentana(): void {
  if (ajustePendiente) return;
  ajustePendiente = true;
  requestAnimationFrame(() => {
    ajustePendiente = false;
    const todo = raiz!.getBoundingClientRect();
    const figura = mascota.nodo.getBoundingClientRect();
    void puente
      .ajustarVentana({
        ancho: Math.ceil(todo.width),
        alto: Math.ceil(todo.height),
        mascotaAncho: Math.ceil(figura.width),
        mascotaAlto: Math.ceil(figura.height),
      })
      .then((anclaje) => {
        raiz!.dataset.horizontal = anclaje.horizontal;
        raiz!.dataset.vertical = anclaje.vertical;
      });
  });
}

function silenciada(): boolean {
  return estadoApp.silencioHasta !== null && Date.now() < estadoApp.silencioHasta;
}

function actualizarMascota(): void {
  mascota.ocultar(estadoApp.oculta);
  if (silenciada()) mascota.ponerEstado("dormido");
  else if (hablando) mascota.ponerEstado("hablando");
  else if (reaccionando || (cajaAbierta && hayResultados)) mascota.ponerEstado("contento");
  else mascota.ponerEstado("reposo");
}

function disparar(disparador: Disparador): void {
  // Oculta no habla: un bocadillo suelto en la pantalla no se entendería.
  if (!frases || estadoApp.oculta) return;
  const decision = decidir(disparador, Date.now(), estadoApp.silencioHasta, estadoFrases, frases);
  estadoFrases = decision.estado;
  if (decision.frase !== null) bocadillo.decir(decision.frase);
}

const caja = montarCaja(raiz, {
  alPedirCierre: () => void puente.cerrarCaja(),
  alQuedarSinResultado: (consulta) => {
    void puente.registrarSinResultado(consulta);
    disparar("sin-resultado");
  },
  alCambiarTamano: ajustarVentana,
  alBuscar: (tipo) => {
    hayResultados = tipo === "resultados";
    actualizarMascota();
  },
});

const bocadillo = montarBocadillo(raiz, {
  alCambiarTamano: ajustarVentana,
  alCambiar: (visible) => {
    hablando = visible;
    actualizarMascota();
  },
});

const mascota = montarMascota(raiz, tema, {
  alHacerClic: () => {
    if (silenciada()) return;
    reaccionando = true;
    actualizarMascota();
    setTimeout(() => {
      reaccionando = false;
      actualizarMascota();
    }, REACCION_CLIC_MS);
    disparar("clic");
  },
  alArrastrar: () => {
    // Solo se arrastra en reposo: así la ventana es exactamente la mascota.
    if (cajaAbierta) return;
    bocadillo.callar();
    void puente.arrastrarVentana();
  },
});

function ponerEstadoApp(nuevo: EstadoApp): void {
  estadoApp = nuevo;
  caja.ponerAvisoFrases(nuevo.avisoFrases);
  if (silenciada() || nuevo.oculta) bocadillo.callar();
  actualizarMascota();
}

puente.alCambiarDiccionario((diccionario) => caja.ponerDiccionario(diccionario));
puente.alAbrirCaja(() => {
  cajaAbierta = true;
  hayResultados = false;
  caja.abrir();
  actualizarMascota();
});
puente.alCerrarCaja(() => {
  cajaAbierta = false;
  hayResultados = false;
  caja.cerrar();
  actualizarMascota();
});
puente.alCambiarEstado(ponerEstadoApp);
puente.alDisparar((disparador) => {
  if (esDisparador(disparador)) disparar(disparador);
});

void puente.obtenerDiccionario().then((diccionario) => caja.ponerDiccionario(diccionario));
void puente.obtenerFrases().then((recibidas) => {
  frases = recibidas;
});
void puente.obtenerEstado().then(ponerEstadoApp);

raiz.dataset.horizontal = "derecha";
raiz.dataset.vertical = "abajo";
actualizarMascota();
ajustarVentana();
