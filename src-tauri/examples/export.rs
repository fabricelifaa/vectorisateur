//! Essai des exports : cargo run --release --example export -- DESSIN.svg SORTIE_SANS_EXTENSION
use std::{env, fs};
use vectorisateur_lib::export;

fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    let svg = fs::read_to_string(&a[0]).unwrap();
    for (ext, octets) in [
        ("svg", export::svg(&svg)),
        ("png", export::png(&svg, 4)),
        ("pdf", export::pdf(&svg)),
    ] {
        let o = octets.unwrap();
        fs::write(format!("{}.{ext}", a[1]), &o).unwrap();
        println!("{ext} : {} Ko", o.len() / 1024);
    }
}
