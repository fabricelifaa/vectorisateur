use std::path::PathBuf;

fn main() {
    preparer_ligne_de_commande();
    tauri_build::build()
}

/// Tauri exige que tous les fichiers à mettre dans l'installateur existent dès
/// le début, y compris `vectorisateur-cli`, que ce même projet construit. Sur
/// une machine vierge il n'existe pas encore : on pose un fichier provisoire
/// vide, que Cargo remplace par le vrai programme (`beforeBuildCommand`).
fn preparer_ligne_de_commande() {
    let nom = if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        "vectorisateur-cli.exe"
    } else {
        "vectorisateur-cli"
    };
    let dossier = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("target")
        .join("release");
    let fichier = dossier.join(nom);
    if !fichier.exists() {
        std::fs::create_dir_all(&dossier).expect("dossier target/release");
        std::fs::write(&fichier, b"").expect("fichier provisoire de la ligne de commande");
        println!("cargo:warning={nom} pas encore construit : fichier provisoire vide");
    }
}
