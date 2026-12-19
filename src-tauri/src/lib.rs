//! Vectorisateur : la fenêtre envoie une image, le moteur la prépare et la trace.

pub mod couleurs;
pub mod export;
pub mod moteur;

use moteur::{Reglages, Resultat};

/// Appelée par la fenêtre. L'image arrive en octets bruts, les réglages dans
/// l'en-tête « reglages » (JSON). Le tracé tourne à part pour ne pas figer la fenêtre.
#[tauri::command]
async fn vectoriser(requete: tauri::ipc::Request<'_>) -> Result<Resultat, String> {
    let octets = match requete.body() {
        tauri::ipc::InvokeBody::Raw(o) => o.clone(),
        _ => return Err("Aucune image reçue".into()),
    };
    // Niveau de lissage (1 faible, 2 moyen, 3 fort) dans l'en-tête « niveau ».
    let niveau: u8 = requete
        .headers()
        .get("niveau")
        .and_then(|v| v.to_str().ok())
        .and_then(|t| t.parse().ok())
        .unwrap_or(2);
    let reglages = Reglages::niveau(niveau);
    tauri::async_runtime::spawn_blocking(move || moteur::tracer(&octets, &reglages))
        .await
        .map_err(|e| e.to_string())?
}

/// Ouvre la fenêtre « Enregistrer sous » de Windows et écrit le dessin au format
/// demandé (« svg », « png » ou « pdf ») à la largeur de tirage demandée (cm).
/// Renvoie le chemin du fichier écrit, ou rien si on a annulé.
#[tauri::command]
async fn exporter(
    app: tauri::AppHandle,
    svg: String,
    nom: String,
    format: String,
    largeur_cm: f32,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    if !(1.0..=200.0).contains(&largeur_cm) {
        return Err("La largeur du tirage doit être entre 1 et 200 cm.".into());
    }
    let (libelle, ext) = match format.as_str() {
        "png" => ("Image PNG 300 ppp", "png"),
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
            "png" => export::png(&svg, largeur_cm)?,
            "pdf" => export::pdf(&svg, largeur_cm)?,
            _ => export::svg(&svg, largeur_cm)?,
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
        .invoke_handler(tauri::generate_handler![vectoriser, exporter])
        .run(tauri::generate_context!())
        .expect("impossible de lancer le Vectorisateur");
}
