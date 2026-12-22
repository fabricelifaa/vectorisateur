//! Vectorisateur : la fenêtre envoie une image, le moteur la prépare et la trace.

pub mod couleurs;
pub mod export;
pub mod fond;
pub mod ia;
mod lignes;
pub mod moteur;
pub mod traits;

use moteur::{Reglages, Resultat};
use serde::Serialize;
use tauri::Manager;

fn dossier_ia(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map(ia::dossier_module)
        .map_err(|e| e.to_string())
}

fn entete(requete: &tauri::ipc::Request<'_>, nom: &str) -> Option<String> {
    requete
        .headers()
        .get(nom)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
}

/// Identifiant de l'application : nom du dossier de ses données
/// (%LOCALAPPDATA%\\fr.vectorisateur.bureau sous Windows,
/// ~/Library/Application Support/fr.vectorisateur.bureau sous macOS).
pub const IDENTIFIANT: &str = "fr.vectorisateur.bureau";

/// Dossier du module d'IA, sans passer par la fenêtre (pour la ligne de commande).
/// Même emplacement que celui de la fenêtre.
pub fn dossier_ia_hors_fenetre() -> Option<std::path::PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME")
            .map(|h| std::path::PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share"))
            })
    }?;
    Some(ia::dossier_module(base.join(IDENTIFIANT)))
}

/// Agrandit l'image par IA (si un modèle est demandé) puis la trace.
/// Commun à la fenêtre et à la ligne de commande.
pub fn vectoriser_image(
    octets: &[u8],
    reglages: &Reglages,
    modele: Option<ia::Modele>,
    economie: bool,
    dossier: &std::path::Path,
) -> Result<Resultat, String> {
    let debut = std::time::Instant::now();
    let img = moteur::decoder(octets)?;
    let origine = img.dimensions();
    let mut note = String::new();
    let mut img_trace = None;
    if let Some(m) = modele {
        let machine = ia::machine();
        let profil = if economie {
            ia::Profil::Modeste
        } else {
            machine.profil()
        };
        let p = ia::parametres(profil, &machine);
        let nom = if m == ia::Modele::Esrgan {
            "Real-ESRGAN"
        } else {
            "Real-CUGAN"
        };
        let cle = (empreinte(octets), format!("{m:?} {profil:?}"));
        let deja = MEMOIRE_IA.lock().ok().and_then(|g| {
            g.as_ref()
                .filter(|(e, c, _, _)| *e == cle.0 && *c == cle.1)
                .map(|(_, _, i, n)| (i.clone(), n.clone()))
        });
        if let Some((grand, n)) = deja {
            note = n;
            img_trace = Some(grand);
        } else {
            match ia::agrandir(dossier, m, &img, &p) {
                Ok(Some(grand)) => {
                    note = format!(
                        "{nom} ×2 · réglages {:?} · {}",
                        profil,
                        if p.processeur {
                            "processeur"
                        } else {
                            "carte graphique"
                        }
                    )
                    .to_lowercase();
                    if let Ok(mut g) = MEMOIRE_IA.lock() {
                        *g = Some((cle.0, cle.1, grand.clone(), note.clone()));
                    }
                    img_trace = Some(grand);
                }
                Ok(None) => note = format!("image déjà grande : {nom} non utilisé"),
                Err(e) => note = format!("{nom} non utilisé : {e}"),
            }
        }
    }
    let mut r = moteur::tracer_image(img_trace.unwrap_or(img), origine, reglages, debut)?;
    r.ia = note;
    Ok(r)
}

/// Dernier agrandissement par IA : (empreinte de l'image, modèle, profil, image agrandie, note).
/// Retirer une couleur ou changer le lissage retrace la même image : l'IA n'est pas relancée.
static MEMOIRE_IA: std::sync::Mutex<Option<(u64, String, image::RgbaImage, String)>> =
    std::sync::Mutex::new(None);

fn empreinte(octets: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    octets.hash(&mut h);
    h.finish()
}

/// Appelée par la fenêtre. L'image arrive en octets bruts ; les réglages dans
/// les en-têtes « niveau » (lissage 1, 2 ou 3), « ia » (aucune, esrgan, cugan)
/// « economie » (auto ou modeste), « fond » (retirer, trous ou garder) et « retirees » (couleurs « #rrggbb » retirées, séparées par des virgules). Le tracé tourne à part pour ne pas figer la fenêtre.
#[tauri::command]
async fn vectoriser(
    app: tauri::AppHandle,
    requete: tauri::ipc::Request<'_>,
) -> Result<Resultat, String> {
    let octets = match requete.body() {
        tauri::ipc::InvokeBody::Raw(o) => o.clone(),
        _ => return Err("Aucune image reçue".into()),
    };
    let niveau: u8 = entete(&requete, "niveau")
        .and_then(|t| t.parse().ok())
        .unwrap_or(2);
    let modele = entete(&requete, "ia").and_then(|t| ia::Modele::depuis(&t));
    let economie = entete(&requete, "economie").as_deref() == Some("modeste");
    let mut reglages = Reglages::niveau(niveau);
    reglages.retirees = entete(&requete, "retirees")
        .map(|t| {
            t.split(',')
                .map(|c| c.trim().to_lowercase())
                .filter(|c| c.len() == 7)
                .collect()
        })
        .unwrap_or_default();
    if let Some(f) = entete(&requete, "fond") {
        reglages.fond = f;
    }
    let dossier = dossier_ia(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        vectoriser_image(&octets, &reglages, modele, economie, &dossier)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Serialize)]
struct EtatIa {
    machine: ia::Machine,
    profil: ia::Profil,
    esrgan: bool,
    cugan: bool,
    taille_mo: f32,
}

/// Ce que la fenêtre doit savoir pour proposer l'IA.
#[tauri::command]
async fn etat_ia(app: tauri::AppHandle) -> Result<EtatIa, String> {
    let d = dossier_ia(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let machine = ia::machine();
        let profil = machine.profil();
        Ok(EtatIa {
            profil,
            esrgan: ia::installe(&d, ia::Modele::Esrgan),
            cugan: ia::installe(&d, ia::Modele::Cugan),
            taille_mo: ia::taille_mo(&d, ia::Modele::Esrgan) + ia::taille_mo(&d, ia::Modele::Cugan),
            machine,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Télécharge et installe un modèle (« esrgan » ou « cugan »).
#[tauri::command]
async fn installer_ia(app: tauri::AppHandle, modele: String) -> Result<(), String> {
    let m = ia::Modele::depuis(&modele).ok_or("Modèle inconnu")?;
    let d = dossier_ia(&app)?;
    tauri::async_runtime::spawn_blocking(move || ia::installer(&d, m))
        .await
        .map_err(|e| e.to_string())?
}

/// Retire un modèle du disque.
#[tauri::command]
async fn desinstaller_ia(app: tauri::AppHandle, modele: String) -> Result<(), String> {
    let m = ia::Modele::depuis(&modele).ok_or("Modèle inconnu")?;
    ia::desinstaller(&dossier_ia(&app)?, m)
}

/// Ouvre la fenêtre « Enregistrer sous » de Windows et écrit le dessin au format
/// demandé (« svg », « png » ou « pdf »). `echelle` agrandit le PNG (1, 2 ou 4).
/// Renvoie le chemin du fichier écrit, ou rien si on a annulé.
#[tauri::command]
async fn exporter(
    app: tauri::AppHandle,
    svg: String,
    nom: String,
    format: String,
    echelle: u32,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let (libelle, ext) = match format.as_str() {
        "png" => ("Image PNG", "png"),
        "pdf" => ("Document PDF", "pdf"),
        _ => ("Dessin vectoriel SVG", "svg"),
    };
    tauri::async_runtime::spawn_blocking(move || {
        let choix = app
            .dialog()
            .file()
            .set_title("Enregistrer le dessin")
            .set_file_name(format!("{nom}.{ext}"))
            .add_filter(libelle, &[ext])
            .blocking_save_file();
        let Some(chemin) = choix else { return Ok(None) };
        let chemin = chemin.into_path().map_err(|e| e.to_string())?;
        let octets = match ext {
            "png" => export::png(&svg, echelle.clamp(1, 4))?,
            "pdf" => export::pdf(&svg)?,
            _ => export::svg(&svg)?,
        };
        std::fs::write(&chemin, octets)
            .map_err(|e| format!("Impossible d'écrire le fichier : {e}"))?;
        Ok(Some(chemin.display().to_string()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            vectoriser,
            exporter,
            etat_ia,
            installer_ia,
            desinstaller_ia
        ])
        .run(tauri::generate_context!())
        .expect("impossible de lancer le Vectorisateur");
}
