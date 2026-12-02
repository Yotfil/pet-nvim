// En Windows, sin consola en la compilación final.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    mascota_lib::run();
}
