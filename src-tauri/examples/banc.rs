//! Banc d'essai sans fenêtre : trace une ou plusieurs images et écrit les SVG.
//! Usage : cargo run --release --example banc -- dossier_sortie image1 [image2 ...]
use std::{env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let (sortie, images) = args.split_first().expect("usage : banc dossier_sortie image...");
    fs::create_dir_all(sortie).unwrap();
    for chemin in images {
        let octets = fs::read(chemin).expect("lecture impossible");
        match vectorisateur_lib::tracer(&octets) {
            Ok(r) => {
                let nom = Path::new(chemin).file_stem().unwrap().to_string_lossy();
                let dest = Path::new(sortie).join(format!("{nom}.svg"));
                fs::write(&dest, &r.svg).unwrap();
                println!("{nom} : {}x{} px, {} formes, {} ms -> {}", r.largeur, r.hauteur, r.formes, r.millisecondes, dest.display());
            }
            Err(e) => println!("{chemin} : ERREUR {e}"),
        }
    }
}
