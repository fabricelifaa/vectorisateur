//! Vectorisateur : la fenêtre envoie une image, le moteur la prépare et la trace.

pub mod couleurs;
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
    let reglages: Reglages = requete
        .headers()
        .get("reglages")
        .and_then(|v| v.to_str().ok())
        .and_then(|t| serde_json::from_str(t).ok())
        .unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || moteur::tracer(&octets, &reglages))
        .await
        .map_err(|e| e.to_string())?
}

/// Ouvre la fenêtre « Enregistrer sous » de Windows et écrit le SVG.
/// Renvoie le chemin du fichier écrit, ou rien si on a annulé.
#[tauri::command]
async fn enregistrer_svg(app: tauri::AppHandle, svg: String, nom: String) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let choix = app
            .dialog()
            .file()
            .set_title("Enregistrer le dessin vectoriel")
            .set_file_name(format!("{nom}.svg"))
            .add_filter("Dessin vectoriel SVG", &["svg"])
            .blocking_save_file();
        let Some(chemin) = choix else { return Ok(None) };
        let chemin = chemin.into_path().map_err(|e| e.to_string())?;
        std::fs::write(&chemin, svg).map_err(|e| format!("Impossible d'écrire le fichier : {e}"))?;
        Ok(Some(chemin.display().to_string()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![vectoriser, enregistrer_svg])
        .run(tauri::generate_context!())
        .expect("impossible de lancer le Vectorisateur");
}
