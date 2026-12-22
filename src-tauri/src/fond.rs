//! Retrait du fond : le dessin vectorisé n'a pas de fond, même si l'image en a un.
//!
//! 1. La couleur du fond est lue sur le bord de l'image (couleur unie, ou
//!    dégradé régulier). Si le bord n'a pas de couleur dominante (un décor, une
//!    photo), rien n'est retiré : on ne saurait pas séparer le sujet du décor.
//! 2. Le fond est « inondé » depuis les bords : une zone de la même couleur mais
//!    enfermée dans le dessin (blanc des yeux, chemise) est gardée. L'inondation
//!    ne passe pas par les fentes très fines, pour ne pas fuir dans le dessin.
//! 3. Au bord du dessin, les points sont un mélange du dessin et du fond : au
//!    delà de la moitié ils appartiennent au dessin et prennent sa vraie couleur,
//!    sinon ils sont retirés. Il ne reste donc pas de liseré de la couleur du fond.

use crate::couleurs::{distance, lab_de, Lab};
use image::RgbaImage;
use std::collections::VecDeque;

/// Ce qui a été fait du fond.
#[derive(Debug, Clone, PartialEq)]
pub enum Fond {
    /// Fond retiré : sa couleur et la part de l'image qu'il couvrait.
    Retire { couleur: [u8; 3], part: f32 },
    /// L'image n'avait déjà pas de fond.
    DejaTransparent,
    /// Pas de couleur dominante sur les bords : fond gardé.
    Complexe,
}

/// Couleur du fond en fonction de la position : a + b·x + c·y (x et y de -1 à 1).
struct Modele {
    coef: [[f32; 3]; 3],
    tolerance: f32,
}

impl Modele {
    fn en(&self, x: f32, y: f32) -> Lab {
        let v = |c: usize| self.coef[c][0] + self.coef[c][1] * x + self.coef[c][2] * y;
        Lab {
            l: v(0),
            a: v(1),
            b: v(2),
        }
    }
}

/// Part du bord qui doit avoir la couleur du fond.
const PART_BORD: f32 = 0.55;

fn position(i: usize, n: usize) -> f32 {
    2.0 * i as f32 / (n.max(2) - 1) as f32 - 1.0
}

/// Cherche la couleur du fond sur le bord. `Err(fond)` s'il n'y a rien à retirer.
fn modele(img: &RgbaImage) -> Result<Modele, Fond> {
    let (l, h) = (img.width() as usize, img.height() as usize);
    let bande = (l.min(h) / 100).max(1);
    let pas = (l.max(h) / 600).max(1);
    let mut pts: Vec<(f32, f32, Lab)> = Vec::new();
    let (mut vides, mut total) = (0usize, 0usize);
    for y in (0..h).step_by(pas) {
        for x in (0..l).step_by(pas) {
            if x >= bande && x + bande < l && y >= bande && y + bande < h {
                continue;
            }
            total += 1;
            let p = img.get_pixel(x as u32, y as u32);
            if p[3] < 128 {
                vides += 1;
            } else {
                pts.push((position(x, l), position(y, h), lab_de([p[0], p[1], p[2]])));
            }
        }
    }
    if vides * 10 > total || pts.is_empty() {
        return Err(Fond::DejaTransparent);
    }

    // Couleur la plus présente : case la plus remplie, puis moyenne autour d'elle.
    let mut cases: std::collections::BTreeMap<[i32; 3], usize> = Default::default();
    let case = |c: &Lab| [c.l, c.a, c.b].map(|v| (v / 5.0).round() as i32);
    for p in &pts {
        *cases.entry(case(&p.2)).or_default() += 1;
    }
    let pleine = *cases.iter().max_by_key(|e| *e.1).unwrap().0;
    let depart = pleine.map(|v| v as f32 * 5.0);
    let mut m = Modele {
        coef: depart.map(|v| [v, 0.0, 0.0]),
        tolerance: 0.0,
    };
    // Deux essais : couleur unie, puis dégradé régulier.
    for degrade in [false, true] {
        for _ in 0..8 {
            let proches: Vec<_> = pts
                .iter()
                .filter(|p| distance(&p.2, &m.en(p.0, p.1)) < 10.0)
                .collect();
            if proches.len() < 10 {
                break;
            }
            m.coef = ajuster(&proches, degrade);
        }
        let mut ecarts: Vec<f32> = pts
            .iter()
            .map(|p| distance(&p.2, &m.en(p.0, p.1)))
            .filter(|&d| d < 10.0)
            .collect();
        if ecarts.len() as f32 >= PART_BORD * pts.len() as f32 {
            // Tolérance selon le grain du fond (papier, défauts du JPG).
            ecarts.sort_by(f32::total_cmp);
            m.tolerance = (ecarts[ecarts.len() * 9 / 10] * 1.6 + 1.0).clamp(5.5, 9.0);
            return Ok(m);
        }
    }
    Err(Fond::Complexe)
}

/// Moindres carrés : couleur moyenne, avec une pente en x et en y si `degrade`.
fn ajuster(pts: &[&(f32, f32, Lab)], degrade: bool) -> [[f32; 3]; 3] {
    let n = pts.len() as f64;
    let moyenne =
        |f: &dyn Fn(&(f32, f32, Lab)) -> f32| pts.iter().map(|p| f(p) as f64).sum::<f64>() / n;
    let (mx, my) = (moyenne(&|p| p.0), moyenne(&|p| p.1));
    let (mut xx, mut xy, mut yy) = (1e-6, 0.0, 1e-6);
    for p in pts {
        let (x, y) = (p.0 as f64 - mx, p.1 as f64 - my);
        xx += x * x;
        xy += x * y;
        yy += y * y;
    }
    let det = xx * yy - xy * xy;
    let canal = |f: &dyn Fn(&Lab) -> f32| {
        let mv = moyenne(&|p| f(&p.2));
        if !degrade || det < 1e-3 {
            return [mv as f32, 0.0, 0.0];
        }
        let (mut xv, mut yv) = (0.0, 0.0);
        for p in pts {
            let v = f(&p.2) as f64 - mv;
            xv += (p.0 as f64 - mx) * v;
            yv += (p.1 as f64 - my) * v;
        }
        let b = (xv * yy - yv * xy) / det;
        let c = (yv * xx - xv * xy) / det;
        [(mv - b * mx - c * my) as f32, b as f32, c as f32]
    };
    [canal(&|c| c.l), canal(&|c| c.a), canal(&|c| c.b)]
}

/// Maximum glissant sur une fenêtre de côté 2·rayon+1, le long de lignes puis de
/// colonnes. Renvoie, pour chaque point, l'indice du point le plus fort autour.
fn plus_fort(v: &[f32], l: usize, h: usize, rayon: usize) -> Vec<u32> {
    let mut ligne = vec![0u32; v.len()];
    crate::lignes::remplir(&mut ligne, l, |y, sortie| {
        for (x, s) in sortie.iter_mut().enumerate() {
            let (a, b) = (x.saturating_sub(rayon), (x + rayon).min(l - 1));
            let mut m = y * l + a;
            for i in y * l + a..=y * l + b {
                if v[i] > v[m] {
                    m = i;
                }
            }
            *s = m as u32;
        }
    });
    let mut out = vec![0u32; v.len()];
    crate::lignes::remplir(&mut out, l, |y, sortie| {
        let (a, b) = (y.saturating_sub(rayon), (y + rayon).min(h - 1));
        sortie.copy_from_slice(&ligne[a * l..(a + 1) * l]);
        for yy in a + 1..=b {
            for (s, &i) in sortie.iter_mut().zip(&ligne[yy * l..(yy + 1) * l]) {
                if v[i as usize] > v[*s as usize] {
                    *s = i;
                }
            }
        }
    });
    out
}

/// Distance (en points, 4 voisins) à la zone `zone`, comptée jusqu'à `max`.
fn distance_a(zone: &[bool], l: usize, h: usize, max: u8) -> Vec<u8> {
    let mut d: Vec<u8> = zone.iter().map(|&z| if z { 0 } else { u8::MAX }).collect();
    let mut file: VecDeque<usize> = (0..zone.len()).filter(|&i| zone[i]).collect();
    while let Some(i) = file.pop_front() {
        if d[i] >= max {
            continue;
        }
        for j in voisins(i, l, h) {
            if d[j] == u8::MAX {
                d[j] = d[i] + 1;
                file.push_back(j);
            }
        }
    }
    d
}

fn voisins(i: usize, l: usize, h: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (i % l, i / l);
    [
        (x > 0).then(|| i - 1),
        (x + 1 < l).then(|| i + 1),
        (y > 0).then(|| i - l),
        (y + 1 < h).then(|| i + l),
    ]
    .into_iter()
    .flatten()
}

/// Étend `zone` de proche en proche dans les points où `permis` est vrai.
fn inonder(zone: &mut [bool], l: usize, h: usize, permis: impl Fn(usize) -> bool) {
    let mut file: VecDeque<usize> = (0..zone.len()).filter(|&i| zone[i]).collect();
    while let Some(i) = file.pop_front() {
        for j in voisins(i, l, h) {
            if !zone[j] && permis(j) {
                zone[j] = true;
                file.push_back(j);
            }
        }
    }
}

/// Rend le fond transparent. `facteur` : agrandissement de l'image préparée.
/// `trous` : retirer aussi les zones de la couleur du fond enfermées dans le dessin.
/// `aplats` : la même image déjà réduite à ses couleurs franches (logos). Le fond y
/// est cherché sans grain ni points mélangés : la limite est nette d'avance.
pub fn retirer(img: &mut RgbaImage, aplats: Option<&RgbaImage>, facteur: u32, trous: bool) -> Fond {
    let vue = aplats.unwrap_or(img);
    let m = match modele(vue) {
        Ok(m) => m,
        Err(f) => return f,
    };
    let (l, h) = (img.width() as usize, img.height() as usize);
    let n = l * h;
    let f = facteur.max(1) as usize;
    // Écart de chaque point avec la couleur du fond à cet endroit.
    let mut ecart = vec![0.0f32; n];
    let brut = vue.as_raw();
    crate::lignes::remplir(&mut ecart, l, |y, sortie| {
        for (x, e) in sortie.iter_mut().enumerate() {
            let p = &brut[(y * l + x) * 4..][..4];
            if p[3] >= 128 {
                let fond = m.en(position(x, l), position(y, h));
                *e = distance(&lab_de([p[0], p[1], p[2]]), &fond);
            }
        }
    });
    let proche: Vec<bool> = ecart.iter().map(|&e| e < m.tolerance).collect();

    // Cœur du fond : points dont tout le voisinage a la couleur du fond.
    let autres: Vec<bool> = proche.iter().map(|&p| !p).collect();
    // (Logos : pas de grain, donc pas de fuite à craindre : tout le fond compte.)
    let fente = if aplats.is_some() { 0 } else { f };
    let loin = distance_a(&autres, l, h, fente as u8 + 1);
    let coeur: Vec<bool> = loin.iter().map(|&d| d as usize > fente).collect();
    let mut zone: Vec<bool> = (0..n)
        .map(|i| {
            let (x, y) = (i % l, i / l);
            coeur[i] && (trous || x == 0 || y == 0 || x + 1 == l || y + 1 == h)
        })
        .collect();
    inonder(&mut zone, l, h, |i| coeur[i]);
    // Le cœur est plus étroit que le fond : on rend la marge enlevée.
    let marge = distance_a(&zone, l, h, f as u8 + 2);
    inonder(&mut zone, l, h, |i| proche[i] && marge[i] != u8::MAX);
    if !zone.iter().any(|&z| z) {
        return Fond::Complexe;
    }

    // Bord du dessin : part du dessin dans chaque point, d'après le point le plus
    // éloigné du fond juste à côté.
    let rayon = (f * 3).div_ceil(2);
    let fort = plus_fort(&ecart, l, h, rayon);
    let part = |i: usize| ecart[i] / ecart[fort[i] as usize].max(1e-3);
    if aplats.is_none() {
        let bande = distance_a(&zone, l, h, rayon as u8 + 1);
        inonder(&mut zone, l, h, |i| bande[i] != u8::MAX && part(i) < 0.5);
    }

    // Poussières : îlots minuscules restés au milieu du fond.
    let mini = (2 * f) * (2 * f);
    let mut vu = zone.clone();
    for depart in 0..n {
        if vu[depart] {
            continue;
        }
        vu[depart] = true;
        let mut ilot = vec![depart];
        let mut k = 0;
        while k < ilot.len() {
            for j in voisins(ilot[k], l, h) {
                if !vu[j] {
                    vu[j] = true;
                    ilot.push(j);
                }
            }
            k += 1;
        }
        if ilot.len() < mini {
            ilot.iter().for_each(|&i| zone[i] = true);
        }
    }

    // Les points mélangés gardés prennent la vraie couleur du dessin.
    let bord = distance_a(&zone, l, h, rayon as u8);
    let avant = img.as_raw().clone();
    let dst: &mut [u8] = img;
    for i in 0..n {
        if zone[i] {
            dst[i * 4 + 3] = 0;
        } else if aplats.is_none()
            && bord[i] != u8::MAX
            && part(i) < 0.9
            && ecart[fort[i] as usize] > 20.0
        {
            let s = fort[i] as usize * 4;
            dst[i * 4..i * 4 + 3].copy_from_slice(&avant[s..s + 3]);
        }
    }

    let retires: Vec<usize> = (0..n).filter(|&i| zone[i]).collect();
    let mut somme = [0u64; 3];
    for &i in &retires {
        for (c, s) in somme.iter_mut().enumerate() {
            *s += avant[i * 4 + c] as u64;
        }
    }
    Fond::Retire {
        couleur: somme.map(|s| (s / retires.len() as u64) as u8),
        part: retires.len() as f32 / n as f32,
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use image::Rgba;

    /// Anneau noir sur un fond : le centre a la couleur du fond.
    fn anneau(fond: impl Fn(u32, u32) -> [u8; 3]) -> RgbaImage {
        RgbaImage::from_fn(200, 200, |x, y| {
            let d = ((x as f32 - 100.0).powi(2) + (y as f32 - 100.0).powi(2)).sqrt();
            let k = (1.0 - ((d - 45.0).abs() - 15.0)).clamp(0.0, 1.0); // bord adouci
            let c = fond(x, y).map(|v| (v as f32 * (1.0 - k) + 10.0 * k) as u8);
            Rgba([c[0], c[1], c[2], 255])
        })
    }
    fn alpha(img: &RgbaImage, x: u32, y: u32) -> u8 {
        img.get_pixel(x, y)[3]
    }

    #[test]
    fn fond_uni_centre_garde_ou_troue() {
        let base = anneau(|_, _| [250, 250, 250]);
        let mut a = base.clone();
        assert!(matches!(
            retirer(&mut a, None, 1, false),
            Fond::Retire { .. }
        ));
        assert_eq!(
            (alpha(&a, 2, 2), alpha(&a, 100, 100), alpha(&a, 55, 100)),
            (0, 255, 255)
        );
        let mut b = base.clone();
        retirer(&mut b, None, 1, true);
        assert_eq!((alpha(&b, 2, 2), alpha(&b, 100, 100)), (0, 0));
        // Pas de liseré clair : tout point gardé touchant le vide est sombre.
        for y in 1..199 {
            for x in 1..199 {
                let vide = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                    .iter()
                    .any(|&(u, v)| alpha(&b, u, v) == 0);
                if alpha(&b, x, y) > 0 && vide {
                    assert!(b.get_pixel(x, y)[0] < 60, "liseré en {x},{y}");
                }
            }
        }
    }

    #[test]
    fn fond_degrade() {
        let mut a = anneau(|x, y| [120 + (x / 2) as u8, 200, 255 - (y / 3) as u8]);
        assert!(matches!(
            retirer(&mut a, None, 1, false),
            Fond::Retire { .. }
        ));
        assert_eq!((alpha(&a, 5, 195), alpha(&a, 195, 5)), (0, 0));
        assert_eq!(alpha(&a, 55, 100), 255);
    }

    #[test]
    fn decor_et_transparent_non_touches() {
        let mut decor = anneau(|x, y| {
            let v = ((x / 10) * 71 + (y / 10) * 113) % 256;
            [v as u8, (v * 3 % 256) as u8, (v * 7 % 256) as u8]
        });
        let copie = decor.clone();
        assert_eq!(retirer(&mut decor, None, 1, false), Fond::Complexe);
        assert!(decor == copie);
        let mut vide = RgbaImage::new(50, 50);
        assert_eq!(retirer(&mut vide, None, 1, false), Fond::DejaTransparent);
    }
}
