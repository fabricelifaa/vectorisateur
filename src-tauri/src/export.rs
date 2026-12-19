//! Exports à la taille d'origine de l'image déposée : SVG, PNG et PDF.
//! (Décision du 2026-12-19 : pas de largeur de tirage, on garde les
//! dimensions de l'image de départ.)

/// Points par pouce supposés pour le PDF : 96, la valeur d'écran de Windows.
/// Une image de 736 pixels donne ainsi une page de 552 points (19,5 cm),
/// comme le PDF de l'outil de référence.
pub const PPP_PDF: f32 = 96.0;

fn arbre(svg: &str) -> Result<resvg::usvg::Tree, String> {
    resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default())
        .map_err(|e| format!("Dessin illisible : {e}"))
}

/// SVG tel quel : sa largeur et sa hauteur sont celles de l'image d'origine.
pub fn svg(svg: &str) -> Result<Vec<u8>, String> {
    arbre(svg)?; // vérifie qu'il est lisible
    Ok(svg.as_bytes().to_vec())
}

/// PNG aux dimensions de l'image d'origine, fond transparent là où il n'y a pas de dessin.
pub fn png(svg: &str) -> Result<Vec<u8>, String> {
    let t = arbre(svg)?;
    let lp = t.size().width().round().max(1.0) as u32;
    let hp = t.size().height().round().max(1.0) as u32;
    let mut pix = resvg::tiny_skia::Pixmap::new(lp, hp).ok_or("Taille d'image trop grande")?;
    resvg::render(
        &t,
        resvg::tiny_skia::Transform::identity(),
        &mut pix.as_mut(),
    );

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
        let mut w = enc.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(&rgba).map_err(|e| e.to_string())?;
    }
    Ok(sortie)
}

/// PDF de vrais tracés vectoriels, page aux proportions de l'image d'origine.
pub fn pdf(svg: &str) -> Result<Vec<u8>, String> {
    let t = arbre(svg)?;
    svg2pdf::to_pdf(
        &t,
        svg2pdf::ConversionOptions::default(),
        svg2pdf::PageOptions { dpi: PPP_PDF },
    )
    .map_err(|e| format!("Export PDF impossible : {e}"))
}
