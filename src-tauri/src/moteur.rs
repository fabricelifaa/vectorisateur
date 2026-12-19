//! Moteur du Vectorisateur : préparation de l'image puis tracé avec VTracer.
//!
//! 1. Préparation : l'image est agrandie si elle est petite (pour que le tracé
//!    ne suive pas l'escalier des pixels), puis lissée très légèrement pour
//!    effacer les blocs du JPG et le grain.
//! 2. Tracé : VTracer, sur l'image préparée.
//! 3. Le SVG obtenu est ramené à la taille de l'image d'origine (viewBox).

use image::{imageops, RgbaImage};
use serde::{Deserialize, Serialize};
use std::time::Instant;

/// Réglages du tracé. Les valeurs par défaut sont celles du préréglage « T-shirt ».
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Reglages {
    /// Côté visé (en pixels) après agrandissement. 0 = pas d'agrandissement.
    pub cote_cible: u32,
    /// Agrandissement maximal (×).
    pub agrandissement_max: u32,
    /// Lissage avant tracé, en pixels de l'image d'origine (0 = aucun).
    pub lissage: f32,
    /// Précision des couleurs, 1 à 8 (8 = toutes les nuances).
    pub precision_couleurs: i32,
    /// Écart minimal entre deux couches de couleur (plus petit = plus de couleurs).
    pub ecart_couleurs: i32,
    /// Taille des plus petites taches gardées, en pixels de l'image d'origine.
    pub taches: f32,
    /// Angle (degrés) au-delà duquel un coin reste un coin.
    pub coins: i32,
    /// « auto », « aplats » (logos, dessins) ou « illustration ».
    pub mode: String,
    /// Nombre maximal de couleurs en mode aplats.
    pub couleurs_max: usize,
    /// Écart (ΔE Lab) sous lequel deux couleurs sont fusionnées.
    pub fusion: f32,
    /// Part de l'image sous laquelle une couleur de mélange est retirée.
    pub parasite: f32,
    /// Chercher les couleurs seulement dans les zones unies (logos, aplats).
    pub zones_unies: bool,
    /// Formes empilées (true) ou découpées avec de vrais trous (false).
    pub empile: bool,
}

impl Default for Reglages {
    fn default() -> Self {
        Self {
            cote_cible: 1600,
            agrandissement_max: 4,
            lissage: 0.6,
            precision_couleurs: 7,
            ecart_couleurs: 14,
            taches: 2.0,
            coins: 60,
            mode: "auto".into(),
            couleurs_max: 24,
            fusion: 9.0,
            parasite: 0.004,
            zones_unies: true,
            empile: true,
        }
    }
}

#[derive(Serialize)]
pub struct Resultat {
    pub svg: String,
    pub largeur: u32,
    pub hauteur: u32,
    pub formes: usize,
    pub couleurs: Vec<String>,
    /// Mode réellement utilisé : « aplats » ou « illustration ».
    pub mode: String,
    pub millisecondes: u128,
}

/// Agrandit et lisse l'image. Renvoie l'image préparée et le facteur appliqué.
pub fn preparer(img: RgbaImage, r: &Reglages) -> (RgbaImage, u32) {
    let (l, h) = img.dimensions();
    let cote = l.max(h).max(1);
    let facteur = if r.cote_cible == 0 {
        1
    } else {
        r.cote_cible.div_ceil(cote).clamp(1, r.agrandissement_max.max(1))
    };
    let mut img = if facteur > 1 {
        // Catmull-Rom : agrandissement doux, sans les « rebonds » du Lanczos
        // qui créeraient des liserés clairs autour des traits noirs.
        imageops::resize(&img, l * facteur, h * facteur, imageops::FilterType::CatmullRom)
    } else {
        img
    };
    let sigma = r.lissage * facteur as f32;
    if sigma > 0.05 {
        img = imageops::blur(&img, sigma);
    }
    (img, facteur)
}

/// Lit l'image (PNG, JPG, WEBP, BMP), la prépare et la trace.
pub fn tracer(octets: &[u8], r: &Reglages) -> Result<Resultat, String> {
    let debut = Instant::now();
    let img = image::load_from_memory(octets)
        .map_err(|e| format!("Image illisible : {e}"))?
        .to_rgba8();
    let (largeur, hauteur) = img.dimensions();
    let (mut prepa, facteur) = preparer(img, r);
    // Choix du mode : un dessin en aplats se résume à peu de couleurs franches.
    let mut couleurs = Vec::new();
    let voisin = if r.zones_unies { facteur * 2 } else { 0 };
    let reduc = crate::couleurs::Reduction { max: r.couleurs_max.max(2), fusion: r.fusion, parasite: r.parasite };
    let aplats = match r.mode.as_str() {
        "illustration" => None,
        mode => {
            let pal = crate::couleurs::palette(&prepa, &reduc, voisin);
            let ok = mode == "aplats"
                || (pal.len() <= 8 && crate::couleurs::couverture(&prepa, &pal, facteur * 2, 4.0) >= 0.95);
            // Seuils réglés sur 2 images (logo : 0,994 ; anime : 0,837) : à revoir sur la série d'essais.
            ok.then_some(pal)
        }
    };
    if let Some(pal) = &aplats {
        crate::couleurs::appliquer(&mut prepa, pal);
        couleurs = pal.iter().map(|t| { let c = t.rvb(); format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]) }).collect();
    }
    let (lp, hp) = prepa.dimensions();

    let image_couleur = vtracer::ColorImage {
        pixels: prepa.into_raw(),
        width: lp as usize,
        height: hp as usize,
    };

    let mut config = vtracer::Config::from_preset(vtracer::Preset::Poster);
    config.hierarchical = if r.empile {
        vtracer::Hierarchical::Stacked
    } else {
        vtracer::Hierarchical::Cutout
    };
    if aplats.is_some() {
        // Les couleurs sont déjà exactes : VTracer ne doit plus en fusionner.
        config.color_precision = 8;
        config.layer_difference = 1;
    } else {
        config.color_precision = r.precision_couleurs.clamp(1, 8);
        config.layer_difference = r.ecart_couleurs.max(1);
    }
    config.filter_speckle = ((r.taches * facteur as f32).round() as usize).max(1);
    config.corner_threshold = r.coins;
    config.length_threshold = 4.0;
    config.path_precision = Some(1);

    let svg = vtracer::convert(image_couleur, config)?;
    let formes = svg.paths.len();
    let texte = remettre_a_taille(&svg.to_string(), largeur, hauteur, lp, hp);
    Ok(Resultat {
        svg: texte,
        largeur,
        hauteur,
        formes,
        couleurs,
        mode: if aplats.is_some() { "aplats" } else { "illustration" }.into(),
        millisecondes: debut.elapsed().as_millis(),
    })
}

/// Remplace l'en-tête du SVG pour qu'il garde la taille de l'image d'origine
/// tout en contenant les coordonnées de l'image agrandie.
fn remettre_a_taille(svg: &str, l: u32, h: u32, lp: u32, hp: u32) -> String {
    match svg.find("<svg") {
        Some(debut) => {
            let fin = debut + svg[debut..].find('>').unwrap_or(0) + 1;
            format!(
                "{}<svg version=\"1.1\" xmlns=\"http://www.w3.org/2000/svg\" width=\"{l}\" height=\"{h}\" viewBox=\"0 0 {lp} {hp}\">{}",
                &svg[..debut],
                &svg[fin..]
            )
        }
        None => svg.to_string(),
    }
}
