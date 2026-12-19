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
    /// Passes de lissage qui respecte les bords (filtre bilatéral), 0 = aucune.
    pub bilateral: u32,
    /// Écart de couleur (0-255) sous lequel deux points sont lissés ensemble.
    pub bilateral_couleur: f32,
    /// Longueur minimale d'un segment de courbe (plus grand = courbes plus souples).
    pub longueur: f64,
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
            bilateral: 1,
            bilateral_couleur: 24.0,
            longueur: 4.0,
        }
    }
}

impl Reglages {
    /// Réglages pour un niveau de lissage : 1 = faible, 2 = moyen (défaut), 3 = fort.
    pub fn niveau(n: u8) -> Self {
        let base = Self::default();
        match n {
            1 => Self { bilateral: 0, lissage: 0.5, taches: 1.5, ..base },
            3 => Self { bilateral: 2, bilateral_couleur: 28.0, lissage: 0.7, taches: 3.0, coins: 90, longueur: 6.0, ecart_couleurs: 15, ..base },
            _ => base,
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
    /// Ce que l'IA a fait (vide si elle n'a pas été demandée).
    pub ia: String,
}

/// Agrandit et lisse l'image. `deja` = agrandissement déjà fait (par l'IA), 1 sinon.
/// Renvoie l'image préparée et l'agrandissement total par rapport à l'image d'origine.
pub fn preparer(mut img: RgbaImage, r: &Reglages, deja: u32) -> (RgbaImage, u32) {
    let deja = deja.max(1);
    // Lissage qui respecte les bords, fait avant l'agrandissement (plus rapide).
    // Inutile après l'IA, qui a déjà nettoyé l'image.
    if deja == 1 {
        for _ in 0..r.bilateral {
            img = bilateral(&img, 2, 1.5, r.bilateral_couleur);
        }
    }
    let (l, h) = img.dimensions();
    let cote_origine = (l.max(h) / deja).max(1);
    let total = if r.cote_cible == 0 {
        deja
    } else {
        r.cote_cible.div_ceil(cote_origine).clamp(1, r.agrandissement_max.max(1)).max(deja)
    };
    let facteur = (total / deja).max(1);
    let mut img = if facteur > 1 {
        // Catmull-Rom : agrandissement doux, sans les « rebonds » du Lanczos
        // qui créeraient des liserés clairs autour des traits noirs.
        imageops::resize(&img, l * facteur, h * facteur, imageops::FilterType::CatmullRom)
    } else {
        img
    };
    let total = deja * facteur;
    let sigma = r.lissage * total as f32;
    if sigma > 0.05 {
        img = imageops::blur(&img, sigma);
    }
    (img, total)
}

/// Lit l'image (PNG, JPG, WEBP, BMP), la prépare et la trace.
pub fn tracer(octets: &[u8], r: &Reglages) -> Result<Resultat, String> {
    let debut = Instant::now();
    let img = decoder(octets)?;
    let taille = img.dimensions();
    tracer_image(img, taille, r, debut)
}

/// Lit une image PNG, JPG, WEBP ou BMP.
pub fn decoder(octets: &[u8]) -> Result<RgbaImage, String> {
    Ok(image::load_from_memory(octets)
        .map_err(|e| format!("Image illisible : {e}"))?
        .to_rgba8())
}

/// Trace une image déjà lue. `origine` est la taille de l'image de départ
/// (différente de celle de `img` quand l'IA l'a déjà agrandie).
pub fn tracer_image(img: RgbaImage, origine: (u32, u32), r: &Reglages, debut: Instant) -> Result<Resultat, String> {
    let (largeur, hauteur) = origine;
    // Si l'image a déjà été agrandie (IA), le flou et les taches se règlent
    // par rapport à l'image d'origine.
    let deja = (img.width() / largeur.max(1)).max(1);
    let (mut prepa, facteur) = preparer(img, r, deja);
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
    config.length_threshold = r.longueur;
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
        ia: String::new(),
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

/// Filtre bilatéral : chaque point devient la moyenne de ses voisins proches
/// *et de couleur proche*. Le grain s'efface dans les zones, les contours restent nets.
pub fn bilateral(img: &RgbaImage, rayon: i32, sigma_espace: f32, sigma_couleur: f32) -> RgbaImage {
    let (l, h) = (img.width() as i32, img.height() as i32);
    let mut poids_espace = Vec::new();
    for dy in -rayon..=rayon {
        for dx in -rayon..=rayon {
            poids_espace.push((-((dx * dx + dy * dy) as f32) / (2.0 * sigma_espace * sigma_espace)).exp());
        }
    }
    let table_couleur: Vec<f32> = (0..=765 * 765 / 3)
        .map(|d2| (-(d2 as f32) / (2.0 * sigma_couleur * sigma_couleur)).exp())
        .collect();
    let src = img.as_raw();
    let mut sortie = img.clone();
    let dst: &mut [u8] = &mut sortie;
    for y in 0..h {
        for x in 0..l {
            let i = ((y * l + x) * 4) as usize;
            let c = [src[i] as i32, src[i + 1] as i32, src[i + 2] as i32];
            let mut acc = [0.0f32; 4];
            let mut somme = 0.0f32;
            let mut k = 0;
            for dy in -rayon..=rayon {
                let yy = (y + dy).clamp(0, h - 1);
                for dx in -rayon..=rayon {
                    let xx = (x + dx).clamp(0, l - 1);
                    let j = ((yy * l + xx) * 4) as usize;
                    let d = [src[j] as i32 - c[0], src[j + 1] as i32 - c[1], src[j + 2] as i32 - c[2]];
                    let d2 = ((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) / 3) as usize;
                    let w = poids_espace[k] * table_couleur[d2.min(table_couleur.len() - 1)];
                    k += 1;
                    for n in 0..4 {
                        acc[n] += w * src[j + n] as f32;
                    }
                    somme += w;
                }
            }
            for n in 0..4 {
                dst[i + n] = (acc[n] / somme).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    sortie
}
