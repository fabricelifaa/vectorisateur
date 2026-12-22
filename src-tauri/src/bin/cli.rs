//! Vectorisateur en ligne de commande : les mêmes réglages que la fenêtre,
//! pour traiter une ou plusieurs images sans l'ouvrir.
//!
//! Exemple : vectorisateur-cli logo.png --format svg,pdf --lissage fort

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use vectorisateur_lib::{export, ia, moteur::Reglages, vectoriser_image};

const AIDE: &str = "\
Vectorisateur (ligne de commande) : transforme des images en dessins vectoriels.
Tout se passe sur l'ordinateur : aucune image n'est envoyée sur internet.

Utilisation :
  vectorisateur-cli [options] IMAGE [IMAGE...]

IMAGE peut être un fichier, un dossier (toutes ses images) ou un nom
avec * (par exemple *.jpg).

Options :
  -f, --format FORMATS     svg, png ou pdf ; plusieurs séparés par des virgules
                           (par défaut : svg).
  -o, --sortie DOSSIER     Dossier où enregistrer (par défaut : à côté de l'image).
      --fond CHOIX         retirer (par défaut) : le dessin n'a pas de fond ;
                           trous : retire aussi les zones de la couleur du fond
                           enfermées dans le dessin ; garder : laisse le fond.
      --taille N           PNG 1, 2 ou 4 fois plus grand que l'image, redessiné net
                           (par défaut : 4 ; 8000 pixels de côté au plus). Le SVG
                           et le PDF gardent la taille de l'image d'origine.
  -l, --lissage NIVEAU     faible, moyen ou fort (par défaut : moyen).
  -r, --retirer COULEURS   Couleurs à retirer, séparées par des virgules,
                           par exemple \"#da2221,#f1f1f1\". Leurs zones prennent
                           la couleur restante la plus proche.
  -c, --couleurs           Affiche les couleurs trouvées, sans rien enregistrer
                           (pour choisir celles à retirer).
      --ia MODELE          Agrandissement par IA avant le tracé : cugan ou esrgan.
                           Le modèle s'installe une fois depuis la fenêtre de
                           l'application, ou avec --installer-ia.
      --econome            Réglages d'IA pour ordinateur modeste.
      --installer-ia MODELE  Télécharge le modèle d'IA (cugan ou esrgan), puis quitte.
  -h, --aide               Affiche cette aide.
  -V, --version            Affiche la version.

Le fichier s'appelle comme l'image, suivi de « -vectorise » :
  logo.png  ->  logo-vectorise.svg

Formats d'image acceptés : PNG, JPG, WEBP, BMP.
";

struct Options {
    images: Vec<PathBuf>,
    formats: Vec<String>,
    sortie: Option<PathBuf>,
    niveau: u8,
    fond: String,
    taille: u32,
    retirees: Vec<String>,
    lister: bool,
    ia: Option<ia::Modele>,
    econome: bool,
    installer: Option<ia::Modele>,
}

fn lire_options() -> Result<Option<Options>, String> {
    let mut o = Options {
        images: Vec::new(),
        formats: vec!["svg".into()],
        sortie: None,
        niveau: 2,
        fond: "retirer".into(),
        taille: 4,
        retirees: Vec::new(),
        lister: false,
        ia: None,
        econome: false,
        installer: None,
    };
    let mut args = std::env::args_os().skip(1);
    let modele = |v: String| {
        ia::Modele::depuis(&v.to_lowercase())
            .ok_or(format!("Modèle d'IA inconnu : « {v} » (cugan ou esrgan)."))
    };
    while let Some(a) = args.next() {
        let texte = a.to_string_lossy().to_string();
        // Valeur de l'option (« --format svg » ou « --format=svg »).
        let (nom, valeur_jointe) = match texte.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n.to_string(), Some(v.to_string())),
            _ => (texte.clone(), None),
        };
        let mut valeur = |nom: &str| -> Result<String, String> {
            match valeur_jointe.clone() {
                Some(v) => Ok(v),
                None => args
                    .next()
                    .map(|v| v.to_string_lossy().to_string())
                    .ok_or(format!("Il manque une valeur après {nom}.")),
            }
        };
        match nom.as_str() {
            "-h" | "--aide" | "--help" | "/?" => {
                print!("{AIDE}");
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("Vectorisateur {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "-f" | "--format" => {
                o.formats = valeur(&nom)?
                    .split(',')
                    .map(|f| f.trim().to_lowercase())
                    .filter(|f| !f.is_empty())
                    .collect();
                if let Some(f) = o
                    .formats
                    .iter()
                    .find(|f| !["svg", "png", "pdf"].contains(&f.as_str()))
                {
                    return Err(format!("Format inconnu : « {f} » (svg, png ou pdf)."));
                }
            }
            "-o" | "--sortie" => o.sortie = Some(PathBuf::from(valeur(&nom)?)),
            "-l" | "--lissage" => {
                o.niveau = match valeur(&nom)?.to_lowercase().as_str() {
                    "faible" | "1" => 1,
                    "moyen" | "2" => 2,
                    "fort" | "3" => 3,
                    v => {
                        return Err(format!(
                            "Lissage inconnu : « {v} » (faible, moyen ou fort)."
                        ))
                    }
                }
            }
            "--fond" => {
                o.fond = valeur(&nom)?.to_lowercase();
                if !["retirer", "trous", "garder"].contains(&o.fond.as_str()) {
                    return Err(format!(
                        "Choix de fond inconnu : « {} » (retirer, trous ou garder).",
                        o.fond
                    ));
                }
            }
            "--taille" => {
                let v = valeur(&nom)?;
                o.taille = match v.trim_start_matches(['x', '×']) {
                    "1" => 1,
                    "2" => 2,
                    "4" => 4,
                    _ => return Err(format!("Taille inconnue : « {v} » (1, 2 ou 4).")),
                }
            }
            "-r" | "--retirer" => {
                for c in valeur(&nom)?.split(',') {
                    let c = c.trim().to_lowercase();
                    let c = if c.starts_with('#') {
                        c
                    } else {
                        format!("#{c}")
                    };
                    if c.len() != 7 || !c[1..].chars().all(|x| x.is_ascii_hexdigit()) {
                        return Err(format!("Couleur mal écrite : « {c} » (exemple : #da2221)."));
                    }
                    o.retirees.push(c);
                }
            }
            "-c" | "--couleurs" => o.lister = true,
            "--ia" => o.ia = Some(modele(valeur(&nom)?)?),
            "--econome" => o.econome = true,
            "--installer-ia" => o.installer = Some(modele(valeur(&nom)?)?),
            n if n.starts_with('-') && n.len() > 1 => {
                return Err(format!(
                    "Option inconnue : « {n} ». Voir vectorisateur-cli --aide."
                ))
            }
            _ => o.images.extend(developper(&texte)?),
        }
    }
    if o.images.is_empty() && o.installer.is_none() {
        return Err("Aucune image indiquée. Exemple : vectorisateur-cli logo.png\nVoir vectorisateur-cli --aide.".into());
    }
    Ok(Some(o))
}

/// Extensions d'image acceptées.
const EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "webp", "bmp"];

fn est_image(p: &Path) -> bool {
    p.is_file()
        && p.extension()
            .map(|e| EXTENSIONS.contains(&e.to_string_lossy().to_lowercase().as_str()))
            .unwrap_or(false)
}

/// Un argument donne une ou plusieurs images :
/// - un dossier : toutes ses images (sans les sous-dossiers) ;
/// - un nom avec * ou ? (« *.jpg ») : les fichiers qui correspondent. Le terminal
///   de Windows ne le fait pas lui-même, contrairement à celui du Mac ;
/// - sinon, le fichier tel quel.
fn developper(arg: &str) -> Result<Vec<PathBuf>, String> {
    let chemin = PathBuf::from(arg);
    if chemin.is_dir() {
        let mut v: Vec<PathBuf> = std::fs::read_dir(&chemin)
            .map_err(|e| format!("{arg} : dossier illisible ({e})"))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| est_image(p) && !nom_de(p).ends_with("-vectorise"))
            .collect();
        v.sort();
        if v.is_empty() {
            return Err(format!(
                "{arg} : aucune image PNG, JPG, WEBP ou BMP dans ce dossier."
            ));
        }
        return Ok(v);
    }
    let modele = chemin
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    if !modele.contains(['*', '?']) {
        return Ok(vec![chemin]);
    }
    let dossier = match chemin.parent() {
        Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let mut v: Vec<PathBuf> = std::fs::read_dir(&dossier)
        .map_err(|e| format!("{} : dossier illisible ({e})", dossier.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.is_file()
                && correspond(
                    &modele.to_lowercase(),
                    &p.file_name().unwrap().to_string_lossy().to_lowercase(),
                )
        })
        .collect();
    v.sort();
    if v.is_empty() {
        return Err(format!("Aucun fichier ne correspond à « {arg} »."));
    }
    Ok(v)
}

fn nom_de(p: &Path) -> String {
    p.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// « * » = n'importe quelle suite de lettres, « ? » = une lettre.
fn correspond(modele: &str, nom: &str) -> bool {
    let (m, n): (Vec<char>, Vec<char>) = (modele.chars().collect(), nom.chars().collect());
    let (mut i, mut j, mut etoile, mut reprise) = (0, 0, None, 0);
    while j < n.len() {
        if i < m.len() && (m[i] == '?' || m[i] == n[j]) {
            i += 1;
            j += 1;
        } else if i < m.len() && m[i] == '*' {
            etoile = Some(i);
            reprise = j;
            i += 1;
        } else if let Some(e) = etoile {
            i = e + 1;
            reprise += 1;
            j = reprise;
        } else {
            return false;
        }
    }
    m[i..].iter().all(|&c| c == '*')
}

fn nom_modele(m: ia::Modele) -> &'static str {
    match m {
        ia::Modele::Esrgan => "Real-ESRGAN",
        ia::Modele::Cugan => "Real-CUGAN",
    }
}

fn traiter(image: &Path, o: &Options, dossier_ia: &Path) -> Result<(), String> {
    let octets = std::fs::read(image).map_err(|e| format!("lecture impossible ({e})"))?;
    let mut reglages = Reglages::niveau(o.niveau);
    reglages.retirees = o.retirees.clone();
    reglages.fond = o.fond.clone();
    let r = vectoriser_image(&octets, &reglages, o.ia, o.econome, dossier_ia)?;

    let couleurs = if r.palette.is_empty() {
        "nuances libres".to_string()
    } else if r.couleurs.len() < r.palette.len() {
        format!("{} couleurs sur {}", r.couleurs.len(), r.palette.len())
    } else {
        format!("{} couleurs", r.couleurs.len())
    };
    let temps = format!("{:.1}", r.millisecondes as f64 / 1000.0).replace('.', ",");
    println!(
        "{} : {} × {} px, {}, {}, {} formes, {} s{}",
        image.display(),
        r.largeur,
        r.hauteur,
        if r.mode == "aplats" {
            "logo / aplats"
        } else {
            "illustration"
        },
        couleurs,
        r.formes,
        temps,
        if r.ia.is_empty() {
            String::new()
        } else {
            format!(" (IA : {})", r.ia)
        }
    );

    if r.fond == "complexe" {
        println!(
            "  fond gardé : les bords de l'image n'ont pas de couleur dominante (décor ou photo)"
        );
    }

    if o.lister {
        for p in &r.palette {
            println!(
                "  {}  {:>5} %{}",
                p.hex,
                format!("{:.1}", p.part * 100.0).replace('.', ","),
                if p.active { "" } else { "  (retirée)" }
            );
        }
        return Ok(());
    }

    let dossier = match &o.sortie {
        Some(d) => d.clone(),
        None => image.parent().map(Path::to_path_buf).unwrap_or_default(),
    };
    std::fs::create_dir_all(&dossier)
        .map_err(|e| format!("dossier de sortie impossible à créer ({e})"))?;
    let base = image
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "dessin".into());
    for f in &o.formats {
        let contenu = match f.as_str() {
            "png" => export::png(&r.svg, o.taille)?,
            "pdf" => export::pdf(&r.svg)?,
            _ => export::svg(&r.svg)?,
        };
        let chemin = dossier.join(format!("{base}-vectorise.{f}"));
        std::fs::write(&chemin, contenu)
            .map_err(|e| format!("impossible d'écrire {} ({e})", chemin.display()))?;
        println!("  -> {}", chemin.display());
    }
    Ok(())
}

fn main() -> ExitCode {
    let o = match lire_options() {
        Ok(Some(o)) => o,
        Ok(None) => return ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let Some(dossier_ia) = vectorisateur_lib::dossier_ia_hors_fenetre() else {
        eprintln!("Dossier des données de l'application introuvable.");
        return ExitCode::FAILURE;
    };

    if let Some(m) = o.installer {
        if ia::installe(&dossier_ia, m) {
            println!("{} est déjà installé.", nom_modele(m));
        } else {
            println!(
                "Téléchargement de {} depuis sa page officielle (environ 50 Mo)…",
                nom_modele(m)
            );
            if let Err(e) = ia::installer(&dossier_ia, m) {
                eprintln!("Installation impossible : {e}");
                return ExitCode::FAILURE;
            }
            println!("{} installé.", nom_modele(m));
        }
        if o.images.is_empty() {
            return ExitCode::SUCCESS;
        }
    }
    if let Some(m) = o.ia {
        if !ia::installe(&dossier_ia, m) {
            eprintln!(
                "{} n'est pas installé. Installe-le avec : vectorisateur-cli --installer-ia {}",
                nom_modele(m),
                if m == ia::Modele::Esrgan {
                    "esrgan"
                } else {
                    "cugan"
                }
            );
            return ExitCode::FAILURE;
        }
    }

    let mut echecs = 0;
    for image in &o.images {
        if let Err(e) = traiter(image, &o, &dossier_ia) {
            eprintln!("{} : {e}", image.display());
            echecs += 1;
        }
    }
    if echecs > 0 {
        eprintln!(
            "{echecs} image(s) sur {} n'ont pas pu être traitées.",
            o.images.len()
        );
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
