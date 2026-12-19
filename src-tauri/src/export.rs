//! Exports à la taille réelle du tirage : SVG, PNG (300 ppp) et PDF.

/// Points par pouce du PNG exporté (qualité d'impression DTF).
pub const PPP: f32 = 300.0;

fn arbre(svg: &str) -> Result<resvg::usvg::Tree, String> {
    resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default())
        .map_err(|e| format!("Dessin illisible : {e}"))
}

/// Hauteur (cm) correspondant à une largeur (cm), en gardant les proportions.
fn hauteur_cm(t: &resvg::usvg::Tree, largeur_cm: f32) -> f32 {
    largeur_cm * t.size().height() / t.size().width()
}

/// SVG dont la taille est écrite en centimètres : il s'ouvre à la taille du tirage.
pub fn svg(svg: &str, largeur_cm: f32) -> Result<Vec<u8>, String> {
    let t = arbre(svg)?;
    let h = hauteur_cm(&t, largeur_cm);
    let debut = svg.find("<svg").ok_or("SVG sans en-tête")?;
    let fin = debut + svg[debut..].find('>').ok_or("SVG sans en-tête")?;
    let mut entete = svg[debut..fin].to_string();
    for (attr, val) in [("width", largeur_cm), ("height", h)] {
        if let Some(i) = entete.find(&format!(" {attr}=\"")) {
            let j = i + attr.len() + 3;
            let k = j + entete[j..].find('"').unwrap_or(0);
            entete.replace_range(j..k, &format!("{val:.2}cm"));
        }
    }
    Ok(format!("{}{}{}", &svg[..debut], entete, &svg[fin..]).into_bytes())
}

/// PNG à 300 points par pouce, fond transparent là où il n'y a pas de dessin.
/// La résolution est inscrite dans le fichier (les logiciels d'impression la lisent).
pub fn png(svg: &str, largeur_cm: f32) -> Result<Vec<u8>, String> {
    let t = arbre(svg)?;
    let lp = (largeur_cm / 2.54 * PPP).round().max(1.0) as u32;
    let hp = (hauteur_cm(&t, largeur_cm) / 2.54 * PPP).round().max(1.0) as u32;
    let mut pix = resvg::tiny_skia::Pixmap::new(lp, hp).ok_or("Taille d'image trop grande")?;
    let echelle = lp as f32 / t.size().width();
    resvg::render(&t, resvg::tiny_skia::Transform::from_scale(echelle, echelle), &mut pix.as_mut());

    // tiny-skia garde les couleurs « prémultipliées » : on les remet en couleurs normales.
    let mut rgba = Vec::with_capacity((lp * hp * 4) as usize);
    for p in pix.pixels() {
        let c = p.demultiply();
        rgba.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }

    let mut sortie = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut sortie, lp, hp);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let par_metre = (PPP / 0.0254).round() as u32;
        enc.set_pixel_dims(Some(png::PixelDimensions { xppu: par_metre, yppu: par_metre, unit: png::Unit::Meter }));
        let mut w = enc.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(&rgba).map_err(|e| e.to_string())?;
    }
    Ok(sortie)
}

/// PDF de vrais tracés vectoriels, page à la taille du tirage.
pub fn pdf(svg: &str, largeur_cm: f32) -> Result<Vec<u8>, String> {
    let t = arbre(svg)?;
    // La page mesure (largeur SVG × 72 / ppp) points : on choisit les ppp qui
    // donnent exactement la largeur demandée.
    let ppp = t.size().width() / (largeur_cm / 2.54);
    svg2pdf::to_pdf(&t, svg2pdf::ConversionOptions::default(), svg2pdf::PageOptions { dpi: ppp })
        .map_err(|e| format!("Export PDF impossible : {e}"))
}
