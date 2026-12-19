//! Essai du module d'IA tel que l'application l'utilise.
//! Usage : cargo run --release --example ia -- DOSSIER_MODULE SORTIE IMAGE...
//! Pour chaque image : chaque modèle × chaque profil, temps de l'IA et du tracé.
use std::{env, fs, path::Path, time::Instant};
use vectorisateur_lib::{ia, moteur};

fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    let (module, sortie) = (Path::new(&a[0]), Path::new(&a[1]));
    fs::create_dir_all(sortie).unwrap();
    let machine = ia::machine();
    println!("machine : {:?} -> profil {:?}", machine, machine.profil());
    for chemin in &a[2..] {
        let nom = Path::new(chemin)
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .to_string();
        let img = moteur::decoder(&fs::read(chemin).unwrap()).unwrap();
        for m in [ia::Modele::Cugan, ia::Modele::Esrgan] {
            for profil in [ia::Profil::Puissant, ia::Profil::Moyen, ia::Profil::Modeste] {
                let mut p = ia::parametres(profil, &machine);
                // « Modeste » simule aussi un PC sans carte graphique (processeur seul).
                let sans_carte = env::var("SANS_CARTE").is_ok() && profil == ia::Profil::Modeste;
                if sans_carte {
                    p.processeur = true;
                    p.tuile = 192;
                    p.cote_max = 800;
                }
                let t = Instant::now();
                let res = ia::agrandir(module, m, &img, &p);
                let t_ia = t.elapsed().as_millis();
                match res {
                    Ok(Some(grand)) => {
                        grand.save(sortie.join(format!("{nom}-{m:?}-{profil:?}.png"))).unwrap();
                        let t2 = Instant::now();
                        let r = moteur::tracer_image(grand, img.dimensions(), &moteur::Reglages::niveau(2), t2).unwrap();
                        let fichier = sortie.join(format!("{nom}-{m:?}-{profil:?}.svg"));
                        fs::write(&fichier, &r.svg).unwrap();
                        println!("{nom:>8} {m:?} {profil:?} (tuile {}, cpu {}) : IA {t_ia} ms, tracé {} ms, {} formes [{}]", p.tuile, p.processeur, r.millisecondes, r.formes, r.mode);
                    }
                    Ok(None) => println!("{nom:>8} {m:?} {profil:?} : image trop grande pour ce profil, IA non utilisée"),
                    Err(e) => println!("{nom:>8} {m:?} {profil:?} : ERREUR {e}"),
                }
            }
        }
    }
}
