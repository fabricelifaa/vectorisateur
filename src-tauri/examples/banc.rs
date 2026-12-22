//! Banc d'essai sans fenêtre.
//! Trace une image avec plusieurs jeux de réglages et fabrique une planche de
//! comparaison : vue entière + agrandissement à 800 % d'une zone, côte à côte.
//!
//! Usage :
//!   cargo run --release --example banc -- SORTIE IMAGE X,Y,L,H VARIANTE...
//!   VARIANTE = nom  ou  nom:cle=valeur,cle=valeur   (clés = champs de Reglages)
//!   X,Y,L,H  = zone à agrandir, en pixels de l'image d'origine.

use image::{imageops, Rgba, RgbaImage};
use std::{env, fs, path::Path};
use vectorisateur_lib::couleurs::ecart_images;
use vectorisateur_lib::moteur::{decoder, tracer, tracer_image, Reglages};

const ZOOM: u32 = 8;
const VUE: u32 = 420;

/// Rend le SVG à l'échelle « echelle » (par rapport à l'image d'origine), en ne
/// gardant que la zone (x, y, l, h) donnée en pixels d'origine.
fn rendu_svg(svg: &str, echelle: f32, [x, y, l, h]: [u32; 4], fond: [u8; 3]) -> RgbaImage {
    let arbre = resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default()).unwrap();
    let (lp, hp) = (
        (l as f32 * echelle).round() as u32,
        (h as f32 * echelle).round() as u32,
    );
    let mut pix = resvg::tiny_skia::Pixmap::new(lp, hp).unwrap();
    pix.fill(resvg::tiny_skia::Color::from_rgba8(
        fond[0], fond[1], fond[2], 255,
    ));
    let t =
        resvg::tiny_skia::Transform::from_translate(-(x as f32) * echelle, -(y as f32) * echelle)
            .pre_scale(echelle, echelle);
    resvg::render(&arbre, t, &mut pix.as_mut());
    RgbaImage::from_raw(lp, hp, pix.take()).unwrap()
}

/// Renvoie aussi `source` : une image déjà agrandie (par l'IA) à tracer à la place.
fn lire_variante(spec: &str) -> (String, Reglages, Option<String>) {
    let (nom, reste) = spec.split_once(':').unwrap_or((spec, ""));
    let source = reste
        .split(',')
        .find_map(|p| p.strip_prefix("source="))
        .map(str::to_string);
    // « niveau=N » choisit d'abord le niveau de lissage, les autres clés le modifient.
    let niveau = reste
        .split(',')
        .find_map(|p| p.strip_prefix("niveau="))
        .and_then(|v| v.parse().ok())
        .unwrap_or(2);
    let mut json = serde_json::to_value(Reglages::niveau(niveau)).unwrap();
    for paire in reste
        .split(',')
        .filter(|p| !p.is_empty() && !p.starts_with("niveau=") && !p.starts_with("source="))
    {
        let (k, v) = paire.split_once('=').expect("cle=valeur");
        let val: serde_json::Value =
            serde_json::from_str(v).unwrap_or(serde_json::Value::String(v.into()));
        // « retirees=#aaaaaa+#bbbbbb » : liste de couleurs retirées.
        json[k] = if k == "retirees" {
            serde_json::json!(v.split('+').collect::<Vec<_>>())
        } else {
            val
        };
    }
    (
        nom.to_string(),
        serde_json::from_value(json).expect("réglage inconnu"),
        source,
    )
}

fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    let (sortie, image, zone) = (&a[0], &a[1], &a[2]);
    let z: Vec<u32> = zone.split(',').map(|v| v.parse().unwrap()).collect();
    let (zx, zy, zl, zh) = (z[0], z[1], z[2], z[3]);
    fs::create_dir_all(sortie).unwrap();
    let octets = fs::read(image).unwrap();
    let orig = image::load_from_memory(&octets).unwrap().to_rgba8();
    let (l, h) = orig.dimensions();
    let echelle_vue = VUE as f32 / l.max(h) as f32;
    let (vl, vh) = (
        (l as f32 * echelle_vue) as u32,
        (h as f32 * echelle_vue) as u32,
    );

    let mut colonnes: Vec<(String, RgbaImage, RgbaImage)> = Vec::new();
    // Colonne 1 : l'original (zone agrandie au plus proche, on voit les pixels).
    let vue_o = imageops::resize(&orig, vl, vh, imageops::FilterType::Triangle);
    let zoom_o = imageops::resize(
        &imageops::crop_imm(&orig, zx, zy, zl, zh).to_image(),
        zl * ZOOM,
        zh * ZOOM,
        imageops::FilterType::Nearest,
    );
    colonnes.push(("original".into(), vue_o, zoom_o));

    let stem = Path::new(image)
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .to_string();
    // Variantes tracées en même temps (les temps affichés sont donc un peu longs).
    let faits: Vec<_> = std::thread::scope(|s| {
        let fils: Vec<_> = a[3..]
            .iter()
            .map(|spec| {
                let octets = &octets;
                s.spawn(move || {
                    let (nom, r, source) = lire_variante(spec);
                    let res = match source {
                        Some(s) => tracer_image(
                            decoder(&fs::read(&s).unwrap()).unwrap(),
                            (l, h),
                            &r,
                            std::time::Instant::now(),
                        )
                        .unwrap(),
                        None => tracer(octets, &r).unwrap(),
                    };
                    (nom, res)
                })
            })
            .collect();
        fils.into_iter().map(|f| f.join().unwrap()).collect()
    });
    for (nom, res) in faits {
        // Sans fond : vert sombre derrière, pour voir la transparence et les liserés.
        let derriere = if res.fond == "retire" {
            [20, 90, 60]
        } else {
            [255; 3]
        };
        let (ecart, nets) = ecart_images(&orig, &rendu_svg(&res.svg, 1.0, [0, 0, l, h], derriere));
        fs::write(
            Path::new(sortie).join(format!("{stem}-{nom}.svg")),
            &res.svg,
        )
        .unwrap();
        let ko = res.svg.len() / 1024;
        println!(
            "{stem} {nom:>12} [{}] : {:>6} formes  {:>6} ms  {:>6} Ko  {} couleurs {:?}  fond {}  écart {ecart:.2}  points faux {:.1} %",
            res.mode,
            res.formes,
            res.millisecondes,
            ko,
            res.couleurs.len(),
            res.couleurs.iter().take(6).collect::<Vec<_>>(),
            res.fond,
            nets * 100.0
        );
        let vue = rendu_svg(&res.svg, echelle_vue, [0, 0, l, h], derriere);
        let zoom = rendu_svg(&res.svg, ZOOM as f32, [zx, zy, zl, zh], derriere);
        colonnes.push((nom, vue, zoom));
    }

    // Planche : une ligne de vues entières, une ligne de zooms.
    let lc = vl.max(zl * ZOOM) + 10;
    let planche_h = vh + zh * ZOOM + 20;
    let mut planche = RgbaImage::from_pixel(
        lc * colonnes.len() as u32,
        planche_h,
        Rgba([90, 90, 90, 255]),
    );
    for (i, (_, vue, zoom)) in colonnes.iter().enumerate() {
        let x = i as u32 * lc;
        imageops::overlay(&mut planche, vue, x as i64, 0);
        imageops::overlay(&mut planche, zoom, x as i64, (vh + 10) as i64);
    }
    let dest = Path::new(sortie).join(format!("{stem}-planche.png"));
    planche.save(&dest).unwrap();
    println!(
        "planche : {} (colonnes : {})",
        dest.display(),
        colonnes
            .iter()
            .map(|c| c.0.as_str())
            .collect::<Vec<_>>()
            .join(" | ")
    );
}
