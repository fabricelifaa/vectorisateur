//! Réduction des couleurs « comme l'œil les voit ».
//!
//! 1. On cherche les couleurs principales de l'image (k-moyennes dans l'espace
//!    Lab, où une même distance correspond à une même différence perçue).
//! 2. On fusionne les teintes presque identiques.
//! 3. On retire les couleurs « parasites » des bords : de petites familles de
//!    points dont la couleur n'est qu'un mélange de deux couleurs voisines
//!    (le gris entre un noir et un blanc, par exemple).
//! 4. Chaque point de l'image prend la couleur de la palette la plus proche.

use image::RgbaImage;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Lab {
    pub l: f32,
    pub a: f32,
    pub b: f32,
}

/// Valeur linéaire d'un canal, calculée une fois pour les 256 valeurs possibles.
fn lineaire(c: u8) -> f32 {
    static TABLE: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        std::array::from_fn(|c| {
            let c = c as f32 / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        })
    })[c as usize]
}

pub(crate) fn lab_de(c: [u8; 3]) -> Lab {
    vers_lab(c[0], c[1], c[2])
}

/// Écart perçu (ΔE) entre deux couleurs.
pub(crate) fn distance(p: &Lab, q: &Lab) -> f32 {
    d2(p, q).sqrt()
}

/// Écart perçu moyen entre deux images opaques de même taille, et part des
/// points nettement différents (ΔE > 10). Sert au banc d'essai.
pub fn ecart_images(a: &RgbaImage, b: &RgbaImage) -> (f32, f32) {
    let (mut somme, mut nets, mut n) = (0.0f64, 0u32, 0u32);
    for (p, q) in a.pixels().zip(b.pixels()) {
        let d = distance(&vers_lab(p[0], p[1], p[2]), &vers_lab(q[0], q[1], q[2]));
        somme += d as f64;
        nets += (d > 10.0) as u32;
        n += 1;
    }
    let n = n.max(1);
    ((somme / n as f64) as f32, nets as f32 / n as f32)
}

/// Remplace la valeur de chaque couleur par la moyenne réelle des points qui la
/// prendront. (La recherche favorise les petites zones, ce qui décale un peu les
/// grandes : un fond blanc sortait légèrement bleu.)
pub fn recaler(img: &RgbaImage, teintes: &mut [Teinte]) {
    let centres: Vec<Lab> = teintes.iter().map(|t| t.lab).collect();
    let mut acc = vec![[0.0f64; 4]; teintes.len()];
    for p in img.pixels().step_by(5).filter(|p| p[3] >= 128) {
        let a = &mut acc[plus_proche(&centres, &vers_lab(p[0], p[1], p[2]))];
        for c in 0..3 {
            a[c] += p[c] as f64;
        }
        a[3] += 1.0;
    }
    let total = acc.iter().map(|a| a[3]).sum::<f64>().max(1.0);
    for (t, a) in teintes.iter_mut().zip(acc) {
        if a[3] > 0.0 {
            t.rvb = [0, 1, 2].map(|c| (a[c] / a[3]) as f32);
        }
        t.poids = (a[3] / total) as f32;
    }
    teintes.sort_by(|a, b| b.poids.total_cmp(&a.poids));
}

/// Recalcule la part de chaque couleur dans le dessin (points transparents
/// exclus), après le retrait du fond.
pub fn recompter(img: &RgbaImage, teintes: &mut [Teinte]) {
    let centres: Vec<Lab> = teintes.iter().map(|t| t.lab).collect();
    let mut comptes = vec![0u32; teintes.len()];
    for p in img.pixels().step_by(7).filter(|p| p[3] >= 128) {
        comptes[plus_proche(&centres, &vers_lab(p[0], p[1], p[2]))] += 1;
    }
    let total = comptes.iter().sum::<u32>().max(1) as f32;
    for (t, n) in teintes.iter_mut().zip(comptes) {
        t.poids = n as f32 / total;
    }
    teintes.sort_by(|a, b| b.poids.total_cmp(&a.poids));
}

fn vers_lab(r: u8, g: u8, b: u8) -> Lab {
    let (r, g, b) = (lineaire(r), lineaire(g), lineaire(b));
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let f = |t: f32| {
        if t > 0.008856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    Lab {
        l: 116.0 * fy - 16.0,
        a: 500.0 * (fx - fy),
        b: 200.0 * (fy - fz),
    }
}

fn d2(p: &Lab, q: &Lab) -> f32 {
    (p.l - q.l).powi(2) + (p.a - q.a).powi(2) + (p.b - q.b).powi(2)
}

/// Une couleur de la palette : sa valeur Lab, sa couleur RVB moyenne et son poids.
#[derive(Clone, Debug)]
pub struct Teinte {
    lab: Lab,
    rvb: [f32; 3],
    poids: f32,
}

impl Teinte {
    pub fn rvb(&self) -> [u8; 3] {
        [
            self.rvb[0].round() as u8,
            self.rvb[1].round() as u8,
            self.rvb[2].round() as u8,
        ]
    }
}

/// Réglages de la réduction.
pub struct Reduction {
    /// Nombre maximal de couleurs.
    pub max: usize,
    /// Deux couleurs plus proches que cet écart (en unités Lab ΔE) sont fusionnées.
    pub fusion: f32,
    /// Une couleur couvrant moins que cette part de l'image (0,004 = 0,4 %)
    /// et qui n'est qu'un mélange de deux autres est retirée.
    pub parasite: f32,
    /// Poids d'une couleur dans la recherche : nombre de points à cette puissance.
    /// 1 = selon la surface ; 0,5 = les petites zones distinctes (une bouche, un
    /// nez) comptent davantage et obtiennent plus souvent leur propre couleur.
    pub exposant: f32,
}

/// Petit générateur pseudo-aléatoire, pour un résultat identique à chaque fois.
struct Hasard(u64);
impl Hasard {
    fn suivant(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn reel(&mut self) -> f32 {
        (self.suivant() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Cherche la palette de l'image.
/// `voisin` : distance (en points) à laquelle on compare un point à ses voisins
/// pour savoir s'il est dans une zone unie.
pub fn palette(img: &RgbaImage, r: &Reduction, voisin: u32) -> Vec<Teinte> {
    // Échantillon : couleurs regroupées (avec leur nombre), points transparents ignorés.
    // Seuls les points des zones unies comptent : un point de bord est un
    // mélange de deux couleurs et fausserait la palette.
    let mut comptes: HashMap<[u8; 3], f32> = HashMap::new();
    let (l, h) = img.dimensions();
    let d = voisin.max(1);
    let pas = (((l as u64 * h as u64) / 250_000) as f64).sqrt().max(1.0) as u32;
    let uni = |x: u32, y: u32| {
        let p = img.get_pixel(x, y);
        [
            (x + d, y),
            (x.wrapping_sub(d), y),
            (x, y + d),
            (x, y.wrapping_sub(d)),
        ]
        .iter()
        .all(|&(vx, vy)| {
            if vx >= l || vy >= h {
                return true;
            }
            let q = img.get_pixel(vx, vy);
            (0..3).all(|c| (p[c] as i32 - q[c] as i32).abs() <= 10)
        })
    };
    for y in (0..h).step_by(pas as usize) {
        for x in (0..l).step_by(pas as usize) {
            let p = img.get_pixel(x, y);
            if p[3] < 128 || (voisin > 0 && !uni(x, y)) {
                continue;
            }
            *comptes.entry([p[0], p[1], p[2]]).or_insert(0.0) += 1.0;
        }
    }
    if comptes.is_empty() {
        return vec![];
    }
    // Ordre fixe (la table de comptage n'en a pas) : même image, même palette,
    // à chaque fois. Indispensable pour retrouver une couleur retirée.
    let mut comptes: Vec<([u8; 3], f32)> = comptes.into_iter().collect();
    comptes.sort_unstable_by_key(|e| e.0);
    let points: Vec<(Lab, [f32; 3], f32)> = comptes
        .iter()
        .map(|(c, n)| {
            (
                vers_lab(c[0], c[1], c[2]),
                [c[0] as f32, c[1] as f32, c[2] as f32],
                n.powf(r.exposant),
            )
        })
        .collect();
    let total: f32 = points.iter().map(|p| p.2).sum();

    // k-moyennes++ : premiers centres bien répartis.
    let k = r.max.clamp(1, points.len());
    let mut hasard = Hasard(0x9E37_79B9_7F4A_7C15);
    let mut centres: Vec<Lab> = vec![points.iter().max_by(|a, b| a.2.total_cmp(&b.2)).unwrap().0];
    let mut dmin: Vec<f32> = points.iter().map(|p| d2(&p.0, &centres[0])).collect();
    while centres.len() < k {
        let somme: f32 = points.iter().zip(&dmin).map(|(p, d)| p.2 * d).sum();
        if somme <= 0.0 {
            break;
        }
        let mut cible = hasard.reel() * somme;
        let mut choix = points.len() - 1;
        for (i, (p, d)) in points.iter().zip(&dmin).enumerate() {
            cible -= p.2 * d;
            if cible <= 0.0 {
                choix = i;
                break;
            }
        }
        let c = points[choix].0;
        centres.push(c);
        for (dm, p) in dmin.iter_mut().zip(&points) {
            *dm = dm.min(d2(&p.0, &c));
        }
    }

    // Itérations de Lloyd.
    let mut teintes: Vec<Teinte> = Vec::new();
    for _ in 0..12 {
        let mut acc = vec![(0.0f32, 0.0f32, 0.0f32, [0.0f32; 3], 0.0f32); centres.len()];
        let mut choix = vec![0u32; points.len()];
        crate::lignes::remplir(&mut choix, 1024, |n, bloc| {
            for (c, p) in bloc.iter_mut().zip(&points[n * 1024..]) {
                *c = plus_proche(&centres, &p.0) as u32;
            }
        });
        for (p, &i) in points.iter().zip(&choix) {
            let a = &mut acc[i as usize];
            a.0 += p.0.l * p.2;
            a.1 += p.0.a * p.2;
            a.2 += p.0.b * p.2;
            for c in 0..3 {
                a.3[c] += p.1[c] * p.2;
            }
            a.4 += p.2;
        }
        teintes = acc
            .iter()
            .filter(|a| a.4 > 0.0)
            .map(|a| Teinte {
                lab: Lab {
                    l: a.0 / a.4,
                    a: a.1 / a.4,
                    b: a.2 / a.4,
                },
                rvb: [a.3[0] / a.4, a.3[1] / a.4, a.3[2] / a.4],
                poids: a.4 / total,
            })
            .collect();
        centres = teintes.iter().map(|t| t.lab).collect();
    }

    // Fusion des teintes presque identiques (la plus proche paire d'abord).
    let seuil = r.fusion * r.fusion;
    loop {
        let mut meilleur: Option<(usize, usize, f32)> = None;
        for i in 0..teintes.len() {
            for j in i + 1..teintes.len() {
                let d = d2(&teintes[i].lab, &teintes[j].lab);
                if d < seuil && meilleur.is_none_or(|m| d < m.2) {
                    meilleur = Some((i, j, d));
                }
            }
        }
        let Some((i, j, _)) = meilleur else { break };
        let (a, b) = (teintes[i].clone(), teintes.remove(j));
        let p = a.poids + b.poids;
        let m = |x: f32, y: f32| (x * a.poids + y * b.poids) / p;
        teintes[i] = Teinte {
            lab: Lab {
                l: m(a.lab.l, b.lab.l),
                a: m(a.lab.a, b.lab.a),
                b: m(a.lab.b, b.lab.b),
            },
            rvb: [
                m(a.rvb[0], b.rvb[0]),
                m(a.rvb[1], b.rvb[1]),
                m(a.rvb[2], b.rvb[2]),
            ],
            poids: p,
        };
    }

    // Retrait des couleurs parasites : petites, et situées sur le segment entre
    // deux couleurs plus importantes (un mélange de bord).
    loop {
        let mut retirer = None;
        let mut ordre: Vec<usize> = (0..teintes.len()).collect();
        ordre.sort_by(|&a, &b| teintes[a].poids.total_cmp(&teintes[b].poids));
        'cherche: for &i in &ordre {
            if teintes[i].poids >= r.parasite || teintes.len() <= 2 {
                break;
            }
            for a in 0..teintes.len() {
                for b in a + 1..teintes.len() {
                    if a == i
                        || b == i
                        || teintes[a].poids <= teintes[i].poids
                        || teintes[b].poids <= teintes[i].poids
                    {
                        continue;
                    }
                    if distance_au_segment(&teintes[i].lab, &teintes[a].lab, &teintes[b].lab)
                        < r.fusion
                    {
                        retirer = Some(i);
                        break 'cherche;
                    }
                }
            }
        }
        match retirer {
            Some(i) => {
                teintes.remove(i);
            }
            None => break,
        }
    }
    teintes.sort_by(|a, b| b.poids.total_cmp(&a.poids));
    teintes
}

fn distance_au_segment(p: &Lab, a: &Lab, b: &Lab) -> f32 {
    let ab = [b.l - a.l, b.a - a.a, b.b - a.b];
    let ap = [p.l - a.l, p.a - a.a, p.b - a.b];
    let n = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
    if n == 0.0 {
        return d2(p, a).sqrt();
    }
    let t = ((ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / n).clamp(0.0, 1.0);
    let q = Lab {
        l: a.l + t * ab[0],
        a: a.a + t * ab[1],
        b: a.b + t * ab[2],
    };
    d2(p, &q).sqrt()
}

fn plus_proche(centres: &[Lab], p: &Lab) -> usize {
    let mut meilleur = (0, f32::MAX);
    for (i, c) in centres.iter().enumerate() {
        let d = d2(c, p);
        if d < meilleur.1 {
            meilleur = (i, d);
        }
    }
    meilleur.0
}

/// Donne à chaque point la couleur de la palette la plus proche.
/// Les points à moitié transparents deviennent soit opaques, soit transparents
/// (pas de halo à demi transparent autour du dessin).
pub fn appliquer(img: &mut RgbaImage, teintes: &[Teinte]) {
    if teintes.is_empty() {
        return;
    }
    let centres: Vec<Lab> = teintes.iter().map(|t| t.lab).collect();
    let rvb: Vec<[u8; 3]> = teintes.iter().map(|t| t.rvb()).collect();
    let largeur = img.width() as usize * 4;
    crate::lignes::remplir(img, largeur, |_, ligne| {
        // Un point a souvent la couleur du précédent : on évite de la rechercher.
        let mut avant = ([0u8; 3], usize::MAX);
        for p in ligne.chunks_exact_mut(4) {
            if p[3] < 128 {
                p.fill(0);
                continue;
            }
            let c = [p[0], p[1], p[2]];
            if avant.1 == usize::MAX || avant.0 != c {
                avant = (c, plus_proche(&centres, &lab_de(c)));
            }
            p[..3].copy_from_slice(&rvb[avant.1]);
            p[3] = 255;
        }
    });
}

/// Part des points des zones unies qui sont bien représentés par la palette
/// (écart perçu inférieur à `tolerance`). Proche de 1 pour un logo en aplats.
pub fn couverture(img: &RgbaImage, teintes: &[Teinte], voisin: u32, tolerance: f32) -> f32 {
    if teintes.is_empty() {
        return 0.0;
    }
    let centres: Vec<Lab> = teintes.iter().map(|t| t.lab).collect();
    let (l, h) = img.dimensions();
    let d = voisin.max(1);
    let pas = ((((l as u64 * h as u64) / 100_000) as f64).sqrt().max(1.0)) as usize;
    let (mut bons, mut total) = (0u32, 0u32);
    for y in (d..h.saturating_sub(d)).step_by(pas) {
        for x in (d..l.saturating_sub(d)).step_by(pas) {
            let p = img.get_pixel(x, y);
            if p[3] < 128 {
                continue;
            }
            let uni = [(x + d, y), (x - d, y), (x, y + d), (x, y - d)]
                .iter()
                .all(|&(vx, vy)| {
                    let q = img.get_pixel(vx, vy);
                    (0..3).all(|c| (p[c] as i32 - q[c] as i32).abs() <= 10)
                });
            if !uni {
                continue;
            }
            total += 1;
            let lab = vers_lab(p[0], p[1], p[2]);
            if d2(&centres[plus_proche(&centres, &lab)], &lab) < tolerance * tolerance {
                bons += 1;
            }
        }
    }
    if total == 0 {
        0.0
    } else {
        bons as f32 / total as f32
    }
}

/// Clarté perçue (L de Lab, 0 = noir, 100 = blanc).
pub(crate) fn clarte(r: u8, g: u8, b: u8) -> f32 {
    vers_lab(r, g, b).l
}

impl Teinte {
    /// Couleur écrite « #rrggbb », telle qu'elle apparaît dans le SVG.
    pub fn hex(&self) -> String {
        let c = self.rvb();
        format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
    }
    /// Part de l'image (zones unies) couverte par cette couleur.
    pub fn part(&self) -> f32 {
        self.poids
    }
}

/// Indice de la teinte la plus proche (à l'œil) d'une couleur.
pub fn plus_proche_rvb(teintes: &[Teinte], c: [u8; 3]) -> Option<usize> {
    if teintes.is_empty() {
        return None;
    }
    let centres: Vec<Lab> = teintes.iter().map(|t| t.lab).collect();
    Some(plus_proche(&centres, &vers_lab(c[0], c[1], c[2])))
}

/// Lissage des contours (piste 3), sur une image déjà réduite à sa palette :
/// chaque point prend la couleur la plus présente dans son voisinage
/// (fenêtre carrée de côté 2·rayon+1). Les petites bosses et les marches
/// d'escalier le long des contours disparaissent ; une zone plus large que la
/// fenêtre garde sa forme. Les points transparents comptent comme une couleur.
pub fn lisser_contours(img: &mut RgbaImage, rayon: u32, passes: u32) {
    lisser(img, rayon, passes, false)
}

/// Comme `lisser_contours`, mais les points transparents ne votent pas et ne
/// changent pas : pour une couche de traits, dont la forme est déjà fixée.
pub fn lisser_dans_formes(img: &mut RgbaImage, rayon: u32, passes: u32) {
    lisser(img, rayon, passes, true)
}

fn lisser(img: &mut RgbaImage, rayon: u32, passes: u32, garder_vide: bool) {
    if rayon == 0 || passes == 0 {
        return;
    }
    let (l, h) = (img.width() as usize, img.height() as usize);
    let r = rayon as usize;
    // Étiquettes : une par couleur exacte (la palette compte au plus 255 couleurs).
    let mut couleurs: Vec<[u8; 4]> = Vec::new();
    let mut index: HashMap<[u8; 4], u8> = HashMap::new();
    let mut etiq: Vec<u8> = Vec::with_capacity(l * h);
    for p in img.pixels() {
        let c = if p[3] < 128 { [0, 0, 0, 0] } else { p.0 };
        let n = couleurs.len();
        let e = *index.entry(c).or_insert_with(|| {
            couleurs.push(c);
            n.min(255) as u8
        });
        etiq.push(e);
    }
    if couleurs.len() < 2 || couleurs.len() > 255 {
        return;
    }
    let k = couleurs.len();
    for _ in 0..passes {
        let mut sortie = etiq.clone();
        // Histogramme glissant : colonnes de la fenêtre ajoutées / retirées.
        crate::lignes::remplir(&mut sortie, l, |y, ligne| {
            let (y0, y1) = (y.saturating_sub(r), (y + r).min(h - 1));
            let mut hist = vec![0u32; k];
            let colonne = |hist: &mut Vec<u32>, x: usize, signe: bool| {
                for yy in y0..=y1 {
                    let e = etiq[yy * l + x] as usize;
                    if signe {
                        hist[e] += 1
                    } else {
                        hist[e] -= 1
                    }
                }
            };
            for x in 0..=r.min(l - 1) {
                colonne(&mut hist, x, true);
            }
            for x in 0..l {
                if x > 0 {
                    if x + r < l {
                        colonne(&mut hist, x + r, true);
                    }
                    if x > r {
                        colonne(&mut hist, x - r - 1, false);
                    }
                }
                let ici = etiq[y * l + x] as usize;
                let vide = |e: usize| garder_vide && couleurs[e][3] == 0;
                if vide(ici) {
                    continue;
                }
                // Déjà majoritaire à elle seule : rien à chercher (cas le plus courant).
                let colonnes = (x + r).min(l - 1) + 1 - x.saturating_sub(r);
                if hist[ici] as usize * 2 >= colonnes * (y1 + 1 - y0) {
                    continue;
                }
                // En cas d'égalité, le point garde sa couleur.
                let mut meilleur = ici;
                for (e, &n) in hist.iter().enumerate() {
                    if n > hist[meilleur] && !vide(e) {
                        meilleur = e;
                    }
                }
                ligne[x] = meilleur as u8;
            }
        });
        etiq = sortie;
    }
    for (p, &e) in img.pixels_mut().zip(&etiq) {
        p.0 = couleurs[e as usize];
    }
}
