//! Vectorisateur : la fenêtre envoie une image, le moteur la prépare et la trace.

pub mod couleurs;
pub mod export;
pub mod ia;
pub mod moteur;

use moteur::{Reglages, Resultat};
use serde::Serialize;
use tauri::Manager;

fn dossier_ia(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    app.path().app_local_data_dir().map(ia::dossier_module).map_err(|e| e.to_string())
}

fn entete(requete: &tauri::ipc::Request<'_>, nom: &str) -> Option<String> {
    requete.headers().get(nom).and_then(|v| v.to_str().ok()).map(str::to_string)
}

/// Appelée par la fenêtre. L'image arrive en octets bruts ; les réglages dans
/// les en-têtes « niveau » (lissage 1, 2 ou 3), « ia » (aucune, esrgan, cugan)
/// et « economie » (auto ou modeste). Le tracé tourne à part pour ne pas figer la fenêtre.
#[tauri::command]
async fn vectoriser(app: tauri::AppHandle, requete: tauri::ipc::Request<'_>) -> Result<Resultat, String> {
    let octets = match requete.body() {
        tauri::ipc::InvokeBody::Raw(o) => o.clone(),
        _ => return Err("Aucune image reçue".into()),
    };
    let niveau: u8 = entete(&requete, "niveau").and_then(|t| t.parse().ok()).unwrap_or(2);
    let modele = entete(&requete, "ia").and_then(|t| ia::Modele::depuis(&t));
    let economie = entete(&requete, "economie").as_deref() == Some("modeste");
    let reglages = Reglages::niveau(niveau);
    let dossier = dossier_ia(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let debut = std::time::Instant::now();
        let img = moteur::decoder(&octets)?;
        let origine = img.dimensions();
        let mut note = String::new();
        let mut img_trace = None;
        if let Some(m) = modele {
            let machine = ia::machine();
            let profil = if economie { ia::Profil::Modeste } else { machine.profil() };
            let p = ia::parametres(profil, &machine);
            let nom = if m == ia::Modele::Esrgan { "Real-ESRGAN" } else { "Real-CUGAN" };
            match ia::agrandir(&dossier, m, &img, &p) {
                Ok(Some(grand)) => {
                    note = format!("{nom} ×2 · réglages {:?} · {}", profil, if p.processeur { "processeur" } else { "carte graphique" }).to_lowercase();
                    img_trace = Some(grand);
                }
                Ok(None) => note = format!("image déjà grande : {nom} non utilisé"),
                Err(e) => note = format!("{nom} non utilisé : {e}"),
            }
        }
        let mut r = moteur::tracer_image(img_trace.unwrap_or(img), origine, &reglages, debut)?;
        r.ia = note;
        Ok(r)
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
    tauri::async_runtime::spawn_blocking(move || ia::installer(&d, m)).await.map_err(|e| e.to_string())?
}

/// Retire un modèle du disque.
#[tauri::command]
async fn desinstaller_ia(app: tauri::AppHandle, modele: String) -> Result<(), String> {
    let m = ia::Modele::depuis(&modele).ok_or("Modèle inconnu")?;
    ia::desinstaller(&dossier_ia(&app)?, m)
}

/// Ouvre la fenêtre « Enregistrer sous » de Windows et écrit le dessin au format
/// demandé (« svg », « png » ou « pdf ») à la taille de l'image d'origine.
/// Renvoie le chemin du fichier écrit, ou rien si on a annulé.
#[tauri::command]
async fn exporter(
    app: tauri::AppHandle,
    svg: String,
    nom: String,
    format: String,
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
            "png" => export::png(&svg)?,
            "pdf" => export::pdf(&svg)?,
            _ => export::svg(&svg)?,
        };
        std::fs::write(&chemin, octets).map_err(|e| format!("Impossible d'écrire le fichier : {e}"))?;
        Ok(Some(chemin.display().to_string()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![vectoriser, exporter, etat_ia, installer_ia, desinstaller_ia])
        .run(tauri::generate_context!())
        .expect("impossible de lancer le Vectorisateur");
}
