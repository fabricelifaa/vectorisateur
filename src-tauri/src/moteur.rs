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
    /// Illustrations : côté à ne pas dépasser après agrandissement. Plus grand que
    /// pour les logos : les petits détails (bouche, yeux) y gagnent des bords doux.
    pub cote_illustration: u32,
    /// Illustrations : lissage avant tracé, en pixels de l'image d'origine.
    pub lissage_illustration: f32,
    /// Illustrations : comme `bilateral_couleur`, plus bas pour garder les nuances de peau.
    pub bilateral_illustration: f32,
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
    /// Illustrations : réduire aussi à une palette (sinon nuances libres de VTracer).
    pub palette_illustration: bool,
    /// Nombre maximal de couleurs pour une illustration.
    pub couleurs_illustration: usize,
    /// Illustrations : poids des petites zones dans le choix des couleurs (voir `Reduction`).
    pub exposant_illustration: f32,
    /// Illustrations : écart (ΔE Lab) sous lequel deux couleurs sont fusionnées.
    /// Plus petit qu'en aplats : les nuances de peau sont proches les unes des autres.
    pub fusion_illustration: f32,
    /// Illustrations : tracer les traits sombres et fins à part, par-dessus (piste 1).
    pub traits: bool,
    /// Épaisseur maximale d'un trait, en pixels de l'image d'origine.
    pub traits_largeur: f32,
    /// Écart de clarté (0-100) à partir duquel un point fait partie d'un trait.
    pub traits_contraste: f32,
    /// Passes de lissage des contours après réduction des couleurs (piste 3), 0 = aucune.
    pub contours: u32,
    /// Couleurs retirées par l'utilisateur (« #rrggbb ») : leurs zones prennent
    /// la couleur restante la plus proche.
    pub retirees: Vec<String>,
    /// Fond : « retirer » (défaut), « trous » (aussi les zones de la couleur du
    /// fond enfermées dans le dessin) ou « garder ».
    pub fond: String,
}

impl Default for Reglages {
    fn default() -> Self {
        Self {
            cote_cible: 1600,
            cote_illustration: 3200,
            lissage_illustration: 0.4,
            bilateral_illustration: 14.0,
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
            palette_illustration: true,
            couleurs_illustration: 96,
            exposant_illustration: 0.3,
            fusion_illustration: 2.5,
            traits: true,
            traits_largeur: 2.0,
            traits_contraste: 25.0,
            contours: 2,
            retirees: Vec::new(),
            fond: "retirer".into(),
        }
    }
}

impl Reglages {
    /// Réglages pour un niveau de lissage : 1 = faible, 2 = moyen (défaut), 3 = fort.
    pub fn niveau(n: u8) -> Self {
        let base = Self::default();
        match n {
            1 => Self {
                bilateral: 0,
                lissage: 0.5,
                lissage_illustration: 0.35,
                taches: 1.5,
                contours: 1,
                couleurs_illustration: 128,
                fusion_illustration: 2.0,
                ..base
            },
            3 => Self {
                bilateral: 2,
                bilateral_couleur: 28.0,
                lissage: 0.7,
                lissage_illustration: 0.6,
                bilateral_illustration: 20.0,
                couleurs_illustration: 64,
                fusion_illustration: 3.0,
                taches: 3.0,
                coins: 90,
                longueur: 6.0,
                ecart_couleurs: 15,
                contours: 3,
                ..base
            },
            _ => base,
        }
    }
}

/// Une pastille de couleur proposée dans la fenêtre.
#[derive(Serialize, Clone)]
pub struct Pastille {
    pub hex: String,
    /// Part de l'image (0 à 1).
    pub part: f32,
    /// Gardée (true) ou retirée par l'utilisateur (false).
    pub active: bool,
}

#[derive(Serialize)]
pub struct Resultat {
    pub svg: String,
    pub largeur: u32,
    pub hauteur: u32,
    pub formes: usize,
    pub couleurs: Vec<String>,
    /// Toutes les couleurs trouvées, gardées ou retirées (vide = nuances libres).
    pub palette: Vec<Pastille>,
    /// Mode réellement utilisé : « aplats » ou « illustration ».
    pub mode: String,
    pub millisecondes: u128,
    /// Ce que l'IA a fait (vide si elle n'a pas été demandée).
    pub ia: String,
    /// Ce qui a été fait du fond : « retire », « transparent », « complexe » ou « garde ».
    pub fond: String,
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
        r.cote_cible
            .div_ceil(cote_origine)
            .clamp(1, r.agrandissement_max.max(1))
            .max(deja)
    };
    let facteur = (total / deja).max(1);
    let mut img = if facteur > 1 {
        // Catmull-Rom : agrandissement doux, sans les « rebonds » du Lanczos
        // qui créeraient des liserés clairs autour des traits noirs.
        imageops::resize(
            &img,
            l * facteur,
            h * facteur,
            imageops::FilterType::CatmullRom,
        )
    } else {
        img
    };
    let total = deja * facteur;
    let sigma = r.lissage * total as f32;
    if sigma > 0.05 {
        img = flou(&img, sigma);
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
pub fn tracer_image(
    img: RgbaImage,
    origine: (u32, u32),
    r: &Reglages,
    debut: Instant,
) -> Result<Resultat, String> {
    use crate::couleurs::{appliquer, couverture, lisser_contours, palette, Reduction};
    let (largeur, hauteur) = origine;
    // Si l'image a déjà été agrandie (IA), le flou et les taches se règlent
    // par rapport à l'image d'origine.
    let deja = (img.width() / largeur.max(1)).max(1);
    let (mut prepa, mut facteur) = preparer(img.clone(), r, deja);
    let voisin = if r.zones_unies { facteur * 2 } else { 0 };
    let reduc = |max: usize| Reduction {
        max: max.max(2),
        fusion: r.fusion,
        parasite: r.parasite,
        exposant: 1.0,
    };
    // 1. Type d'image : un dessin en aplats se résume à peu de couleurs franches.
    let mut palette_aplats = match r.mode.as_str() {
        "illustration" => None,
        mode => {
            let pal = palette(&prepa, &reduc(r.couleurs_max), voisin);
            let ok = mode == "aplats"
                || (pal.len() <= 8 && couverture(&prepa, &pal, facteur * 2, 4.0) >= 0.95);
            // Seuils réglés sur 2 images (logo : 0,994 ; anime : 0,837) : à revoir sur la série d'essais.
            ok.then_some(pal)
        }
    };
    let aplats = palette_aplats.is_some();
    if !aplats {
        // Illustration : préparation plus fine que pour un logo.
        let cote = largeur.max(hauteur).max(1);
        let fin = Reglages {
            cote_cible: (r.cote_illustration / cote).max(1) * cote,
            lissage: r.lissage_illustration,
            bilateral_couleur: r.bilateral_illustration,
            ..r.clone()
        };
        (prepa, facteur) = preparer(img, &fin, deja);
    }
    let (lp, hp) = prepa.dimensions();
    // 2. Fond : rendu transparent, sauf demande contraire.
    let fond = if r.fond == "garder" {
        "garde"
    } else {
        // Logos : le fond est cherché sur l'image réduite à ses couleurs franches.
        let reduite = palette_aplats.as_ref().map(|pal| {
            let mut vue = prepa.clone();
            appliquer(&mut vue, pal);
            lisser_contours(&mut vue, (facteur / 2).max(1), r.contours);
            vue
        });
        let trous = r.fond == "trous";
        match crate::fond::retirer(&mut prepa, reduite.as_ref(), facteur, trous) {
            crate::fond::Fond::Retire { .. } => {
                // La couleur du fond n'est proposée que si le dessin l'utilise aussi.
                if let Some(pal) = &mut palette_aplats {
                    crate::couleurs::recompter(&prepa, pal);
                    let premiere = pal[..pal.len().min(1)].to_vec();
                    pal.retain(|t| t.part() > 0.0005);
                    if pal.is_empty() {
                        *pal = premiere;
                    }
                }
                "retire"
            }
            crate::fond::Fond::DejaTransparent => "transparent",
            crate::fond::Fond::Complexe => "complexe",
        }
    };
    // 3. Illustrations : les traits sombres et fins sont repérés puis effacés de
    //    l'image des couleurs ; ils seront tracés à part, par-dessus.
    let traits = if !aplats && r.traits {
        crate::traits::detecter(
            &prepa,
            r.traits_largeur * facteur as f32,
            r.traits_contraste,
        )
    } else {
        None
    };
    // Couleurs d'origine des traits, gardées avant de les effacer.
    let image_traits = traits
        .as_ref()
        .map(|t| crate::traits::image_traits(t, &prepa));
    if let Some(t) = &traits {
        crate::traits::effacer(&mut prepa, &t.masque, (facteur as usize / 2).max(1));
    }
    // 4. Palette : chaque point prend la couleur gardée la plus proche, puis les
    //    contours sont lissés.
    let palette_complete = match palette_aplats {
        Some(p) => Some(p),
        // Illustration : tous les points comptent (pas seulement les zones unies,
        // car les dégradés n'en ont presque pas) et aucune couleur n'est retirée
        // comme « mélange de bord » (les nuances de peau en sont).
        None if r.palette_illustration => {
            let mut pal = palette(
                &prepa,
                &Reduction {
                    max: r.couleurs_illustration.max(2),
                    fusion: r.fusion_illustration,
                    parasite: 0.0,
                    exposant: r.exposant_illustration,
                },
                0,
            );
            // Chaque couleur devient la vraie moyenne de ses points (le blanc reste blanc).
            crate::couleurs::recaler(&prepa, &mut pal);
            Some(pal)
        }
        None => None,
    };
    let mut pastilles = Vec::new();
    let mut gardees = Vec::new();
    if let Some(pal) = &palette_complete {
        for t in pal {
            let hex = t.hex();
            let active = !r.retirees.contains(&hex);
            if active {
                gardees.push(t.clone());
            }
            pastilles.push(Pastille {
                hex,
                part: t.part(),
                active,
            });
        }
        // Au moins une couleur reste : sinon l'image serait vide.
        if gardees.is_empty() && !pal.is_empty() {
            gardees.push(pal[0].clone());
            pastilles[0].active = true;
        }
        appliquer(&mut prepa, &gardees);
        lisser_contours(&mut prepa, (facteur / 2).max(1), r.contours);
    }
    let couleurs: Vec<String> = gardees.iter().map(|t| t.hex()).collect();
    // 5. Tracé des couleurs, puis des traits par-dessus.
    let exactes = palette_complete.is_some();
    // Les deux couches sont tracées en même temps.
    let (svg, svg_traits) = std::thread::scope(|s| {
        let traits = image_traits.map(|mut it| {
            let gardees = &gardees;
            s.spawn(move || {
                // Chaque trait prend la couleur gardée la plus proche (comme le reste),
                // puis ses couleurs sont lissées à l'intérieur de sa forme.
                if !gardees.is_empty() {
                    appliquer(&mut it, gardees);
                    crate::couleurs::lisser_dans_formes(&mut it, (facteur / 2).max(1), r.contours);
                }
                vtracer::convert(vers_vtracer(it), config(r, facteur, exactes))
            })
        });
        let svg = vtracer::convert(vers_vtracer(prepa), config(r, facteur, exactes));
        let traits = traits.map(|t| {
            t.join()
                .unwrap_or_else(|_| Err("Tracé des traits interrompu".into()))
        });
        (svg, traits)
    });
    let svg = svg?;
    let mut formes = svg.paths.len();
    let mut texte = svg.to_string();
    if let Some(svg_traits) = svg_traits {
        let svg_traits = svg_traits?;
        formes += svg_traits.paths.len();
        let corps = corps_svg(&svg_traits.to_string());
        if let Some(fin) = texte.rfind("</svg>") {
            texte.insert_str(fin, &corps);
        }
    }
    let texte = remettre_a_taille(&texte, largeur, hauteur, lp, hp);
    Ok(Resultat {
        svg: texte,
        largeur,
        hauteur,
        formes,
        couleurs,
        palette: pastilles,
        mode: if aplats { "aplats" } else { "illustration" }.into(),
        millisecondes: debut.elapsed().as_millis(),
        ia: String::new(),
        fond: fond.into(),
    })
}

/// VTracer ne reconnaît la transparence que si elle est assez présente sur cinq
/// lignes de l'image ; sinon il la peint en noir. Une marge transparente ajoutée à
/// droite (hors du dessin final) garantit qu'elle est toujours reconnue.
fn vers_vtracer(mut img: RgbaImage) -> vtracer::ColorImage {
    if img.pixels().any(|p| p[3] == 0) {
        let mut large = RgbaImage::new(img.width() + img.width() / 8 + 2, img.height());
        imageops::replace(&mut large, &img, 0, 0);
        img = large;
    }
    let (l, h) = img.dimensions();
    vtracer::ColorImage {
        pixels: img.into_raw(),
        width: l as usize,
        height: h as usize,
    }
}

/// Réglages de VTracer. `exactes` : les couleurs sont déjà celles de la palette,
/// VTracer ne doit plus en fusionner.
fn config(r: &Reglages, facteur: u32, exactes: bool) -> vtracer::Config {
    let mut config = vtracer::Config::from_preset(vtracer::Preset::Poster);
    config.hierarchical = if r.empile {
        vtracer::Hierarchical::Stacked
    } else {
        vtracer::Hierarchical::Cutout
    };
    if exactes {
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
    config
}

/// Les formes d'un SVG, sans son en-tête ni sa fin.
fn corps_svg(svg: &str) -> String {
    let debut = svg
        .find("<svg")
        .and_then(|d| svg[d..].find('>').map(|f| d + f + 1))
        .unwrap_or(0);
    let fin = svg.rfind("</svg>").unwrap_or(svg.len());
    svg[debut..fin.max(debut)].to_string()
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
            poids_espace
                .push((-((dx * dx + dy * dy) as f32) / (2.0 * sigma_espace * sigma_espace)).exp());
        }
    }
    let table_couleur: Vec<f32> = (0..=765 * 765 / 3)
        .map(|d2| (-(d2 as f32) / (2.0 * sigma_couleur * sigma_couleur)).exp())
        .collect();
    let src = img.as_raw();
    let mut sortie = img.clone();
    crate::lignes::remplir(&mut sortie, l as usize * 4, |y, dst| {
        let y = y as i32;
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
                    let d = [
                        src[j] as i32 - c[0],
                        src[j + 1] as i32 - c[1],
                        src[j + 2] as i32 - c[2],
                    ];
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
                dst[x as usize * 4 + n] = (acc[n] / somme).round().clamp(0.0, 255.0) as u8;
            }
        }
    });
    sortie
}

/// Flou gaussien, en deux passes (lignes puis colonnes).
fn flou(img: &RgbaImage, sigma: f32) -> RgbaImage {
    let rayon = (sigma * 3.0).ceil() as usize;
    let mut poids: Vec<f32> = (0..=2 * rayon)
        .map(|i| (-(i as f32 - rayon as f32).powi(2) / (2.0 * sigma * sigma)).exp())
        .collect();
    let somme: f32 = poids.iter().sum();
    poids.iter_mut().for_each(|p| *p /= somme);
    let (l, h) = (img.width() as usize, img.height() as usize);
    let src = img.as_raw();
    let mut tmp = vec![0.0f32; src.len()];
    crate::lignes::remplir(&mut tmp, l * 4, |y, ligne| {
        for (x, p) in ligne.chunks_exact_mut(4).enumerate() {
            for (k, w) in poids.iter().enumerate() {
                let xx = (x + k).saturating_sub(rayon).min(l - 1);
                let q = &src[(y * l + xx) * 4..][..4];
                for c in 0..4 {
                    p[c] += w * q[c] as f32;
                }
            }
        }
    });
    let mut sortie = img.clone();
    crate::lignes::remplir(&mut sortie, l * 4, |y, ligne| {
        let mut acc = vec![0.0f32; l * 4];
        for (k, w) in poids.iter().enumerate() {
            let yy = (y + k).saturating_sub(rayon).min(h - 1);
            for (a, q) in acc.iter_mut().zip(&tmp[yy * l * 4..][..l * 4]) {
                *a += w * q;
            }
        }
        for (p, a) in ligne.iter_mut().zip(&acc) {
            *p = a.round().clamp(0.0, 255.0) as u8;
        }
    });
    sortie
}
