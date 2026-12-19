//! Vectorisateur : squelette de l'étape 1.
//! Une image arrive de la fenêtre, VTracer la trace, le SVG repart vers la fenêtre.

use serde::Serialize;
use std::time::Instant;

#[derive(Serialize)]
pub struct Resultat {
    pub svg: String,
    pub largeur: u32,
    pub hauteur: u32,
    pub formes: usize,
    pub millisecondes: u128,
}

/// Lit l'image (PNG, JPG, WEBP, BMP) et la trace avec VTracer.
pub fn tracer(octets: &[u8]) -> Result<Resultat, String> {
    let debut = Instant::now();
    let img = image::load_from_memory(octets)
        .map_err(|e| format!("Image illisible : {e}"))?
        .to_rgba8();
    let (largeur, hauteur) = img.dimensions();

    let image_couleur = vtracer::ColorImage {
        pixels: img.into_raw(),
        width: largeur as usize,
        height: hauteur as usize,
    };

    // Réglages provisoires : mode « découpe » (vrais trous, utile en DTF).
    // Les vrais préréglages viennent à l'étape 2.
    let mut config = vtracer::Config::from_preset(vtracer::Preset::Poster);
    config.hierarchical = vtracer::Hierarchical::Cutout;
    config.filter_speckle = 4;

    let svg = vtracer::convert(image_couleur, config)?;
    let formes = svg.paths.len();
    Ok(Resultat {
        svg: svg.to_string(),
        largeur,
        hauteur,
        formes,
        millisecondes: debut.elapsed().as_millis(),
    })
}

/// Appelée par la fenêtre. Le tracé tourne à part pour ne pas figer la fenêtre.
#[tauri::command]
async fn vectoriser(requete: tauri::ipc::Request<'_>) -> Result<Resultat, String> {
    // L'image arrive telle quelle (octets bruts), sans conversion coûteuse.
    let octets = match requete.body() {
        tauri::ipc::InvokeBody::Raw(o) => o.clone(),
        _ => return Err("Aucune image reçue".into()),
    };
    tauri::async_runtime::spawn_blocking(move || tracer(&octets))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![vectoriser])
        .run(tauri::generate_context!())
        .expect("impossible de lancer le Vectorisateur");
}
