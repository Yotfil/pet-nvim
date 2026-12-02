import { defineConfig } from "vite";

// El servidor de desarrollo solo existe con `pnpm tauri dev`; la app compilada
// carga la interfaz desde su propio paquete y no abre ningún puerto.
export default defineConfig({
  clearScreen: false,
  server: { port: 1420, strictPort: true, host: "127.0.0.1" },
  build: {
    target: ["safari15", "chrome110"],
    outDir: "dist",
    emptyOutDir: true,
    // Las imágenes van siempre como archivos del paquete, nunca incrustadas
    // como `data:`: la CSP solo admite imágenes del propio origen.
    assetsInlineLimit: 0,
  },
});
