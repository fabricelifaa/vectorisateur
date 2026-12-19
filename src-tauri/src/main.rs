// Pas de fenêtre de console noire derrière l'application, en version finale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    vectorisateur_lib::run()
}
