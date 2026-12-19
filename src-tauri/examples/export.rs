//! Essai des exports : cargo run --release --example export -- DESSIN.svg LARGEUR_CM SORTIE_SANS_EXTENSION
use std::{env, fs};
use vectorisateur_lib::export;

fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    let svg = fs::read_to_string(&a[0]).unwrap();
    let cm: f32 = a[1].parse().unwrap();
    for (ext, octets) in [("svg", export::svg(&svg, cm)), ("png", export::png(&svg, cm)), ("pdf", export::pdf(&svg, cm))] {
        let o = octets.unwrap();
        fs::write(format!("{}.{ext}", a[2]), &o).unwrap();
        println!("{ext} : {} Ko", o.len() / 1024);
    }
}
