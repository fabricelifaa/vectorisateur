//! Traits de contour (piste 1) : les traits sombres et fins d'un dessin
//! (contour des yeux, mèches, contour du visage) sont repérés, retirés de
//! l'image des couleurs, puis tracés à part en une seule couche posée au-dessus.
//!
//! Un trait est « plus sombre que ce qui l'entoure, et fin ». On le trouve par
//! une fermeture : chaque point prend le point le plus clair de son voisinage
//! (les traits fins disparaissent), puis le plus sombre (les grandes zones
//! sombres reviennent à leur place). Là où l'image fermée est bien plus claire
//! que l'image de départ, il y avait un trait fin. Les grandes zones sombres
//! (un vêtement noir) ne sont donc pas prises pour des traits.

use image::RgbaImage;
use std::collections::VecDeque;

pub struct Traits {
    /// Un booléen par point de l'image préparée : vrai sur un trait.
    pub masque: Vec<bool>,
    /// Part de l'image couverte par les traits.
    pub part: f32,
}

/// Filtre min ou max sur une fenêtre carrée de côté 2·rayon+1 (en deux passes).
fn filtre(v: &[f32], l: usize, h: usize, rayon: usize, max: bool) -> Vec<f32> {
    let pire = if max { f32::MIN } else { f32::MAX };
    let choisir = |a: f32, b: f32| if max { a.max(b) } else { a.min(b) };
    let mut tmp = vec![pire; v.len()];
    crate::lignes::remplir(&mut tmp, l, |y, sortie| {
        let ligne = &v[y * l..(y + 1) * l];
        for (x, s) in sortie.iter_mut().enumerate() {
            let (a, b) = (x.saturating_sub(rayon), (x + rayon).min(l - 1));
            *s = ligne[a..=b].iter().fold(pire, |m, &q| choisir(m, q));
        }
    });
    let mut out = vec![pire; v.len()];
    crate::lignes::remplir(&mut out, l, |y, sortie| {
        for yy in y.saturating_sub(rayon)..=(y + rayon).min(h - 1) {
            for (s, &q) in sortie.iter_mut().zip(&tmp[yy * l..(yy + 1) * l]) {
                *s = choisir(*s, q);
            }
        }
    });
    out
}

/// Repère les traits. `largeur` : épaisseur maximale d'un trait, en points de
/// l'image préparée. `contraste` : écart de clarté (0-100) à partir duquel un
/// point est un trait. Renvoie `None` s'il n'y a presque pas de traits.
pub fn detecter(img: &RgbaImage, largeur: f32, contraste: f32) -> Option<Traits> {
    let (l, h) = (img.width() as usize, img.height() as usize);
    let clarte: Vec<f32> = img
        .pixels()
        .map(|p| {
            if p[3] < 128 {
                100.0
            } else {
                crate::couleurs::clarte(p[0], p[1], p[2])
            }
        })
        .collect();
    let rayon = ((largeur / 2.0).ceil() as usize).max(1);
    let fermee = filtre(&filtre(&clarte, l, h, rayon, true), l, h, rayon, false);
    let ecart: Vec<f32> = fermee.iter().zip(&clarte).map(|(f, c)| f - c).collect();
    let masque: Vec<bool> = ecart
        .iter()
        .zip(img.pixels())
        .map(|(&e, p)| e > contraste && p[3] >= 128)
        .collect();
    let n = masque.iter().filter(|&&m| m).count();
    let part = n as f32 / masque.len().max(1) as f32;
    if part < 0.002 {
        return None;
    }
    Some(Traits { masque, part })
}

/// Efface les traits de l'image des couleurs : chaque point de trait (et une
/// bordure de `marge` points autour, où le trait se mélange au fond) prend la
/// couleur du point hors trait le plus proche.
pub fn effacer(img: &mut RgbaImage, masque: &[bool], marge: usize) {
    let (l, h) = (img.width() as usize, img.height() as usize);
    let m: Vec<f32> = masque.iter().map(|&b| if b { 1.0 } else { 0.0 }).collect();
    let large = if marge > 0 {
        filtre(&m, l, h, marge, true)
    } else {
        m
    };
    let a_remplir: Vec<bool> = large.iter().map(|&v| v > 0.5).collect();
    // Parcours en largeur depuis tous les points hors trait à la fois.
    let mut source: Vec<u32> = (0..l * h)
        .map(|i| if a_remplir[i] { u32::MAX } else { i as u32 })
        .collect();
    let mut file: VecDeque<usize> = (0..l * h).filter(|&i| !a_remplir[i]).collect();
    while let Some(i) = file.pop_front() {
        let (x, y) = (i % l, i / l);
        let voisins = [
            (x > 0).then(|| i - 1),
            (x + 1 < l).then(|| i + 1),
            (y > 0).then(|| i - l),
            (y + 1 < h).then(|| i + l),
        ];
        for j in voisins.into_iter().flatten() {
            if source[j] == u32::MAX {
                source[j] = source[i];
                file.push_back(j);
            }
        }
    }
    let brut = img.as_raw().clone();
    let dst: &mut [u8] = img;
    for i in 0..l * h {
        if a_remplir[i] && source[i] != u32::MAX {
            let s = source[i] as usize * 4;
            dst[i * 4..i * 4 + 4].copy_from_slice(&brut[s..s + 4]);
        }
    }
}

/// Image des seuls traits : chaque point de trait garde sa propre couleur
/// (prise dans `source`, l'image avant effacement), sur fond transparent.
pub fn image_traits(t: &Traits, source: &RgbaImage) -> RgbaImage {
    let mut img = RgbaImage::new(source.width(), source.height());
    for (i, (p, s)) in img.pixels_mut().zip(source.pixels()).enumerate() {
        if t.masque[i] {
            *p = image::Rgba([s[0], s[1], s[2], 255]);
        }
    }
    img
}
