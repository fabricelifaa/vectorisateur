//! Agrandissement par IA (module optionnel, téléchargé à la demande).
//!
//! Deux modèles entraînés sur des dessins d'anime, dans leurs versions
//! officielles « ncnn-vulkan » pour Windows et pour macOS (fonctionnent sur
//! toute carte graphique NVIDIA, AMD, Intel ou puce Apple) :
//! - Real-ESRGAN (xinntao, programme MIT, modèles BSD-3) ;
//! - Real-CUGAN (bilibili, modèles MIT ; programme de nihui, MIT).
//!
//! Le module est téléchargé une seule fois depuis les pages officielles GitHub,
//! son empreinte SHA-256 est vérifiée, et seuls les fichiers utiles sont gardés.
//! Les images ne quittent jamais l'ordinateur.
//!
//! Les réglages (taille des tuiles, nombre de fils, modèle, carte graphique ou
//! processeur) s'adaptent à la puissance du PC : voir [`Profil`].

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Pas de fenêtre noire de console quand on lance un programme d'aide.
#[cfg(windows)]
fn sans_console(c: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    c.creation_flags(0x0800_0000) // CREATE_NO_WINDOW
}
#[cfg(not(windows))]
fn sans_console(c: &mut Command) -> &mut Command {
    c
}

// ---------------------------------------------------------------------------
// Les deux modèles et leurs fichiers officiels
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modele {
    Esrgan,
    Cugan,
}

struct Source {
    dossier: &'static str,
    url: &'static str,
    sha256: &'static str,
    /// Préfixe des fichiers dans l'archive.
    racine: &'static str,
    /// Fichiers gardés (chemin dans l'archive, sans la racine).
    fichiers: &'static [&'static str],
    exe: &'static str,
}

#[cfg(windows)]
const ESRGAN: Source = Source {
    dossier: "realesrgan",
    url: "https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-windows.zip",
    sha256: "abc02804e17982a3be33675e4d471e91ea374e65b70167abc09e31acb412802d",
    racine: "",
    fichiers: &[
        "realesrgan-ncnn-vulkan.exe",
        "vcomp140.dll",
        "models/realesr-animevideov3-x2.bin",
        "models/realesr-animevideov3-x2.param",
        "models/realesrgan-x4plus-anime.bin",
        "models/realesrgan-x4plus-anime.param",
    ],
    exe: "realesrgan-ncnn-vulkan.exe",
};

#[cfg(windows)]
const CUGAN: Source = Source {
    dossier: "realcugan",
    url: "https://github.com/nihui/realcugan-ncnn-vulkan/releases/download/20220728/realcugan-ncnn-vulkan-20220728-windows.zip",
    sha256: "c6e08d46c11704b1e3a1ada9ddd591cb5005f52f132136c8633ba25def400e01",
    racine: "realcugan-ncnn-vulkan-20220728-windows/",
    fichiers: &[
        "realcugan-ncnn-vulkan.exe",
        "vcomp140.dll",
        "LICENSE",
        "models-se/up2x-conservative.bin",
        "models-se/up2x-conservative.param",
        "models-se/up2x-no-denoise.bin",
        "models-se/up2x-no-denoise.param",
        "models-se/up2x-denoise3x.bin",
        "models-se/up2x-denoise3x.param",
    ],
    exe: "realcugan-ncnn-vulkan.exe",
};

// Versions macOS : programmes « universels » (puces Apple et Intel), Vulkan
// fourni par MoltenVK à l'intérieur du programme. Empreintes relevées le 2026-12-19.
#[cfg(not(windows))]
const ESRGAN: Source = Source {
    dossier: "realesrgan",
    url: "https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-macos.zip",
    sha256: "e0ad05580abfeb25f8d8fb55aaf7bedf552c375b5b4d9bd3c8d59764d2cc333a",
    racine: "",
    fichiers: &[
        "realesrgan-ncnn-vulkan",
        "models/realesr-animevideov3-x2.bin",
        "models/realesr-animevideov3-x2.param",
        "models/realesrgan-x4plus-anime.bin",
        "models/realesrgan-x4plus-anime.param",
    ],
    exe: "realesrgan-ncnn-vulkan",
};

#[cfg(not(windows))]
const CUGAN: Source = Source {
    dossier: "realcugan",
    url: "https://github.com/nihui/realcugan-ncnn-vulkan/releases/download/20220728/realcugan-ncnn-vulkan-20220728-macos.zip",
    sha256: "0df908cbb98b480f85897221b96d37b0bdb70f82d81b2c7037fe950dd5c0fa33",
    racine: "realcugan-ncnn-vulkan-20220728-macos/",
    fichiers: &[
        "realcugan-ncnn-vulkan",
        "LICENSE",
        "models-se/up2x-conservative.bin",
        "models-se/up2x-conservative.param",
        "models-se/up2x-no-denoise.bin",
        "models-se/up2x-no-denoise.param",
        "models-se/up2x-denoise3x.bin",
        "models-se/up2x-denoise3x.param",
    ],
    exe: "realcugan-ncnn-vulkan",
};

/// Outils du système pour télécharger et décompresser (présents d'origine
/// sur Windows 10/11 et sur macOS ; le tar de macOS lit aussi les .zip).
const CURL: &str = if cfg!(windows) { "curl.exe" } else { "curl" };
const TAR: &str = if cfg!(windows) { "tar.exe" } else { "tar" };

fn source(m: Modele) -> &'static Source {
    match m {
        Modele::Esrgan => &ESRGAN,
        Modele::Cugan => &CUGAN,
    }
}

impl Modele {
    pub fn depuis(nom: &str) -> Option<Self> {
        match nom {
            "esrgan" => Some(Self::Esrgan),
            "cugan" => Some(Self::Cugan),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Puissance du PC
// ---------------------------------------------------------------------------

/// Ce que l'on sait de l'ordinateur.
#[derive(Clone, Debug, Serialize)]
pub struct Machine {
    /// Nom de la meilleure carte graphique trouvée.
    pub carte: String,
    /// Mémoire vidéo dédiée, en Mo (0 pour une puce intégrée).
    pub memoire_video_mo: u64,
    /// Mémoire vive totale, en Mo.
    pub memoire_mo: u64,
    /// Nombre de cœurs logiques du processeur.
    pub coeurs: usize,
}

/// Les trois niveaux de réglages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Profil {
    /// Carte graphique dédiée avec au moins 4 Go.
    Puissant,
    /// Petite carte dédiée, ou puce intégrée avec au moins 8 Go de mémoire.
    Moyen,
    /// Le reste : petites tuiles, modèle le plus léger, image limitée.
    Modeste,
}

#[cfg(windows)]
pub fn machine() -> Machine {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
    };
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut carte = String::from("aucune carte graphique détectée");
    let mut video = 0u64;
    let mut trouvee = false;
    unsafe {
        if let Ok(fabrique) = CreateDXGIFactory1::<IDXGIFactory1>() {
            let mut i = 0;
            while let Ok(adaptateur) = fabrique.EnumAdapters1(i) {
                i += 1;
                let Ok(desc) = adaptateur.GetDesc1() else {
                    continue;
                };
                if desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
                    continue; // « carte » logicielle de Windows : à ignorer
                }
                let mo = desc.DedicatedVideoMemory as u64 / (1024 * 1024);
                if !trouvee || mo > video {
                    let fin = desc
                        .Description
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(desc.Description.len());
                    carte = String::from_utf16_lossy(&desc.Description[..fin]);
                    video = mo;
                    trouvee = true;
                }
            }
        }
    }
    let mut etat = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    let memoire = unsafe { GlobalMemoryStatusEx(&mut etat) }
        .map(|_| etat.ullTotalPhys / (1024 * 1024))
        .unwrap_or(0);
    Machine {
        carte,
        memoire_video_mo: video,
        memoire_mo: memoire,
        coeurs: std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(2),
    }
}

/// macOS : la mémoire est lue avec `sysctl`. Une puce Apple (M1, M2…) partage
/// sa mémoire avec son processeur graphique : on en compte la moitié comme
/// mémoire vidéo. Sur un Mac Intel, le graphisme n'est pas détaillé : profil moyen.
#[cfg(not(windows))]
pub fn machine() -> Machine {
    let memoire_mo = Command::new("sysctl")
        .args(["-n", "hw.memsize"])
        .output()
        .ok()
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .trim()
                .parse::<u64>()
                .ok()
        })
        .map(|o| o / (1024 * 1024))
        .unwrap_or(0);
    let coeurs = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(2);
    let puce_apple = cfg!(all(target_os = "macos", target_arch = "aarch64"));
    Machine {
        carte: if puce_apple {
            "puce Apple".into()
        } else {
            "graphisme du Mac".into()
        },
        memoire_video_mo: if puce_apple { memoire_mo / 2 } else { 0 },
        memoire_mo,
        coeurs,
    }
}

impl Machine {
    /// Une vraie carte graphique a été trouvée (même intégrée).
    pub fn a_une_carte(&self) -> bool {
        !self.carte.starts_with("aucune")
    }

    pub fn profil(&self) -> Profil {
        // Les puces intégrées annoncent souvent 128 Mo « dédiés » : on ne les
        // compte comme cartes dédiées qu'à partir de 1 Go.
        if self.memoire_video_mo >= 3500 {
            Profil::Puissant
        } else if self.memoire_video_mo >= 1000 || (self.a_une_carte() && self.memoire_mo >= 7500) {
            Profil::Moyen
        } else {
            Profil::Modeste
        }
    }
}

/// Réglages concrets du programme d'IA pour un profil.
#[derive(Clone, Debug, Serialize)]
pub struct Parametres {
    /// Taille des tuiles en points (0 = automatique). Plus petit = moins de mémoire.
    pub tuile: u32,
    /// Fils « lecture:calcul:écriture ».
    pub fils: String,
    /// Utiliser le processeur au lieu de la carte graphique (Real-CUGAN seulement).
    pub processeur: bool,
    /// Au-delà de ce côté (en points), l'image n'est pas confiée à l'IA :
    /// elle est assez grande et le calcul serait trop long.
    pub cote_max: u32,
    /// Real-ESRGAN : modèle léger (animevideov3, 1,2 Mo) ou complet (x4plus-anime, 9 Mo).
    pub esrgan_complet: bool,
}

pub fn parametres(profil: Profil, machine: &Machine) -> Parametres {
    match profil {
        Profil::Puissant => Parametres {
            tuile: 0,
            fils: "1:2:2".into(),
            processeur: false,
            cote_max: 1600,
            esrgan_complet: true,
        },
        Profil::Moyen => Parametres {
            tuile: 200,
            fils: "1:1:1".into(),
            processeur: false,
            cote_max: 1200,
            esrgan_complet: false,
        },
        Profil::Modeste => Parametres {
            // Petite carte : tuiles de 64 px (peu de mémoire vidéo). Processeur seul :
            // la mémoire vive suffit pour des tuiles de 192 px, nettement plus rapides.
            tuile: if machine.a_une_carte() { 64 } else { 192 },
            fils: "1:1:1".into(),
            processeur: !machine.a_une_carte(),
            // Sur le processeur seul, Real-CUGAN met ~18 s pour 735 × 1002 px sur un
            // i7 de 8 cœurs (mesuré) : on limite davantage la taille.
            cote_max: if machine.a_une_carte() { 1200 } else { 800 },
            esrgan_complet: false,
        },
    }
}

// ---------------------------------------------------------------------------
// Installation du module
// ---------------------------------------------------------------------------

/// Le module est-il installé (tous les fichiers présents) ?
pub fn installe(dossier: &Path, m: Modele) -> bool {
    let s = source(m);
    s.fichiers
        .iter()
        .all(|f| dossier.join(s.dossier).join(f).is_file())
}

/// Télécharge (curl du système), vérifie l'empreinte, extrait (tar du système)
/// et ne garde que les fichiers utiles.
pub fn installer(dossier: &Path, m: Modele) -> Result<(), String> {
    let s = source(m);
    let cible = dossier.join(s.dossier);
    let temp = dossier.join(format!("{}-telechargement", s.dossier));
    let _ = std::fs::remove_dir_all(&temp);
    std::fs::create_dir_all(&temp).map_err(|e| e.to_string())?;
    let zip = temp.join("archive.zip");

    let sortie = sans_console(
        Command::new(CURL)
            .args(["-L", "--fail", "--silent", "--show-error", "-o"])
            .arg(&zip)
            .arg(s.url),
    )
    .output()
    .map_err(|e| format!("Téléchargement impossible (curl) : {e}"))?;
    if !sortie.status.success() {
        return Err(format!(
            "Téléchargement impossible. Vérifie la connexion à internet. ({})",
            String::from_utf8_lossy(&sortie.stderr).trim()
        ));
    }

    let octets = std::fs::read(&zip).map_err(|e| e.to_string())?;
    let empreinte: String = Sha256::digest(&octets)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if empreinte != s.sha256 {
        let _ = std::fs::remove_dir_all(&temp);
        return Err("Le fichier téléchargé n'est pas celui attendu (empreinte différente) : il a été effacé.".into());
    }

    let extrait = temp.join("x");
    std::fs::create_dir_all(&extrait).map_err(|e| e.to_string())?;
    let sortie = sans_console(
        Command::new(TAR)
            .arg("-xf")
            .arg(&zip)
            .arg("-C")
            .arg(&extrait),
    )
    .output()
    .map_err(|e| format!("Décompression impossible (tar) : {e}"))?;
    if !sortie.status.success() {
        return Err(format!(
            "Décompression impossible : {}",
            String::from_utf8_lossy(&sortie.stderr).trim()
        ));
    }

    let _ = std::fs::remove_dir_all(&cible);
    for f in s.fichiers {
        let de = extrait.join(format!("{}{}", s.racine, f));
        let vers = cible.join(f);
        std::fs::create_dir_all(vers.parent().unwrap()).map_err(|e| e.to_string())?;
        std::fs::copy(&de, &vers)
            .map_err(|e| format!("Fichier manquant dans l'archive : {f} ({e})"))?;
    }
    // macOS : le programme doit être marqué « exécutable ».
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let exe = cible.join(s.exe);
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    let _ = std::fs::remove_dir_all(&temp);
    if installe(dossier, m) {
        Ok(())
    } else {
        Err("Installation incomplète.".into())
    }
}

/// Retire le module (pour libérer la place).
pub fn desinstaller(dossier: &Path, m: Modele) -> Result<(), String> {
    let p = dossier.join(source(m).dossier);
    if p.exists() {
        std::fs::remove_dir_all(p).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Place occupée sur le disque par le module, en Mo.
pub fn taille_mo(dossier: &Path, m: Modele) -> f32 {
    let s = source(m);
    let total: u64 = s
        .fichiers
        .iter()
        .filter_map(|f| std::fs::metadata(dossier.join(s.dossier).join(f)).ok())
        .map(|m| m.len())
        .sum();
    total as f32 / 1_048_576.0
}

// ---------------------------------------------------------------------------
// Agrandissement
// ---------------------------------------------------------------------------

/// Agrandit l'image ×2 avec le modèle choisi. Renvoie `Ok(None)` quand l'image
/// est déjà assez grande pour ce profil (pas besoin d'IA).
///
/// En cas d'échec sur la carte graphique (pilote trop ancien, mémoire
/// insuffisante), on réessaie avec des tuiles plus petites, puis sur le
/// processeur quand le modèle le permet.
pub fn agrandir(
    dossier: &Path,
    m: Modele,
    img: &image::RgbaImage,
    p: &Parametres,
) -> Result<Option<image::RgbaImage>, String> {
    if img.width().max(img.height()) > p.cote_max {
        return Ok(None);
    }
    if !installe(dossier, m) {
        return Err("Le module d'IA n'est pas installé.".into());
    }
    if m == Modele::Esrgan && p.processeur {
        return Err("Real-ESRGAN a besoin d'une carte graphique. Choisis Real-CUGAN, qui peut tourner sur le processeur.".into());
    }
    let s = source(m);
    let base = dossier.join(s.dossier);
    let travail = std::env::temp_dir().join(format!("vectorisateur-ia-{}", std::process::id()));
    std::fs::create_dir_all(&travail).map_err(|e| e.to_string())?;
    let entree = travail.join("entree.png");
    let sortie = travail.join("sortie.png");
    // L'IA reçoit une image sans transparence : avec un canal de transparence,
    // le modèle léger de Real-ESRGAN rend une image entièrement transparente
    // (constaté le 2026-12-19). La transparence d'origine est remise ensuite.
    image::DynamicImage::ImageRgba8(img.clone())
        .to_rgb8()
        .save(&entree)
        .map_err(|e| e.to_string())?;
    let transparente = img.pixels().any(|px| px[3] < 255);

    // Essais successifs : réglages du profil, puis plus économes.
    let mut essais: Vec<(u32, bool)> = vec![(p.tuile, p.processeur)];
    if !p.processeur {
        essais.push((
            if p.tuile == 0 {
                128
            } else {
                (p.tuile / 2).max(32)
            },
            false,
        ));
        if m == Modele::Cugan {
            essais.push((64, true));
        }
    }
    let mut derniere_erreur = String::new();
    for (tuile, cpu) in essais {
        let _ = std::fs::remove_file(&sortie);
        let mut c = Command::new(base.join(s.exe));
        c.current_dir(&base)
            .arg("-i")
            .arg(&entree)
            .arg("-o")
            .arg(&sortie)
            .args(["-t", &tuile.to_string(), "-j", &p.fils]);
        match m {
            Modele::Esrgan => {
                let nom = if p.esrgan_complet {
                    "realesrgan-x4plus-anime"
                } else {
                    "realesr-animevideov3"
                };
                // x4plus-anime n'existe qu'en ×4 : on le réduit ensuite à ×2.
                let echelle = if p.esrgan_complet { "4" } else { "2" };
                c.args(["-n", nom, "-s", echelle, "-m"])
                    .arg(base.join("models"));
            }
            Modele::Cugan => {
                // « conservative » : retouche le moins possible le dessin.
                c.args(["-s", "2", "-n", "0", "-m"])
                    .arg(base.join("models-se"));
                if cpu {
                    c.args(["-g", "-1"]);
                }
            }
        }
        match sans_console(&mut c).output() {
            Ok(o) if o.status.success() && sortie.is_file() => {
                let mut grand = image::open(&sortie).map_err(|e| e.to_string())?.to_rgba8();
                let _ = std::fs::remove_dir_all(&travail);
                let (l2, h2) = (img.width() * 2, img.height() * 2);
                if grand.dimensions() != (l2, h2) {
                    grand = image::imageops::resize(
                        &grand,
                        l2,
                        h2,
                        image::imageops::FilterType::Triangle,
                    );
                }
                // Remet la transparence d'origine (agrandie simplement), ou une image opaque.
                if !transparente {
                    for g in grand.pixels_mut() {
                        g[3] = 255;
                    }
                } else {
                    let alpha = image::imageops::resize(
                        img,
                        l2,
                        h2,
                        image::imageops::FilterType::CatmullRom,
                    );
                    for (g, a) in grand.pixels_mut().zip(alpha.pixels()) {
                        g[3] = a[3];
                    }
                }
                return Ok(Some(grand));
            }
            Ok(o) => {
                derniere_erreur = String::from_utf8_lossy(&o.stderr)
                    .lines()
                    .last()
                    .unwrap_or("")
                    .to_string()
            }
            Err(e) => derniere_erreur = e.to_string(),
        }
    }
    let _ = std::fs::remove_dir_all(&travail);
    Err(format!(
        "L'IA n'a pas pu agrandir l'image (carte graphique non compatible ?). {derniere_erreur}"
    ))
}

/// Dossier du module dans les données de l'application.
pub fn dossier_module(base: PathBuf) -> PathBuf {
    base.join("ia")
}
