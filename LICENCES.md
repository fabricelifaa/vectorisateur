# Licences des briques du Vectorisateur

Règle du projet : uniquement des licences qui permettent de donner l'application sans publier son code. Potrace (GPL) est écarté.
Relevé fait le 2026-12-19 (mis à jour pour la version 0.4) avec `cargo tree` (version Windows 64 bits). **Aucune licence GPL, LGPL ou AGPL.**

## Briques principales

| Brique | Version | Rôle | Licence |
| --- | --- | --- | --- |
| Tauri | 2.13.1 | Fenêtre et installateur | MIT ou Apache 2.0 |
| wry / tao | 0.58.2 / 0.38.0 | Affichage WebView2, gestion de la fenêtre (avec Tauri) | MIT ou Apache 2.0 / Apache 2.0 |
| VTracer | 0.6.5 | Tracé des formes | MIT ou Apache 2.0 |
| visioncortex | 0.8.10 | Bibliothèque de base de VTracer | MIT ou Apache 2.0 |
| image | 0.25.10 | Lecture PNG, JPG, WEBP, BMP | MIT ou Apache 2.0 |
| tauri-plugin-dialog / rfd | 2.9.0 / 0.18.0 | Fenêtre « Enregistrer sous » de Windows | MIT ou Apache 2.0 / MIT |
| serde_json | 1.0 | Lecture des réglages | MIT ou Apache 2.0 |
| resvg / usvg | 0.45.1 | Export PNG (rendu du dessin) | MIT ou Apache 2.0 |
| tiny-skia | 0.11.4 | Moteur de dessin utilisé par resvg | BSD-3-Clause |
| svg2pdf / pdf-writer | 0.13.0 / 0.12.1 | Export PDF en vrais tracés | MIT ou Apache 2.0 |
| png | 0.18.1 | Écriture du PNG avec la résolution 300 ppp | MIT ou Apache 2.0 |
| sha2 | 0.11 | Vérification de l’empreinte du module d’IA téléchargé | MIT ou Apache 2.0 |
| windows | 0.62 | Détection de la carte graphique et de la mémoire | MIT ou Apache 2.0 |
| NSIS | fourni par Tauri | Fabrication de l'installateur (outil, pas intégré au programme) | zlib |

## Module d’IA (optionnel, téléchargé à la demande, pas dans l’installateur)

Téléchargé par l’utilisateur depuis les pages officielles GitHub, empreinte SHA-256 vérifiée. Licences lues dans les dépôts le 2026-12-19 :

| Brique | Source | Licence |
| --- | --- | --- |
| Real-ESRGAN (modèles realesr-animevideov3, realesrgan-x4plus-anime) | github.com/xinntao/Real-ESRGAN, version v0.2.5.0 | BSD-3-Clause |
| realesrgan-ncnn-vulkan (programmes Windows et macOS) | github.com/xinntao/Real-ESRGAN-ncnn-vulkan | MIT (avec la licence MIT de realsr-ncnn-vulkan, nihui) |
| Real-CUGAN (modèles, bilibili) | github.com/bilibili/ailab/Real-CUGAN | MIT |
| realcugan-ncnn-vulkan (programmes Windows et macOS) | github.com/nihui/realcugan-ncnn-vulkan, version 20220728 | MIT |
| ncnn (moteur de calcul inclus dans les deux programmes) | Tencent/ncnn | BSD-3-Clause |
| MoltenVK (Vulkan sur Mac, inclus dans les versions macOS des deux programmes) | KhronosGroup/MoltenVK | Apache-2.0 |

Si un jour ces fichiers sont inclus dans l’installateur au lieu d’être téléchargés, il faudra joindre leurs textes de licence.

## Licences à surveiller (toutes compatibles)

- **MPL 2.0** : cssparser, cssparser-macros, dtoa-short, selectors, option-ext (apportées par Tauri). La MPL ne demande de publier que les modifications faites *dans ces fichiers-là*. Nous ne les modifions pas, donc rien à publier. À citer dans les mentions de l'application.
- **BSL-1.0** (Boost, en option avec Apache 2.0) : permissive.
- **Unicode-3.0** (données Unicode, via Tauri), **BSD-2/BSD-3**, **Zlib**, **Unlicense**, **0BSD**, **CC0** : permissives, il suffit de citer.

## Liste complète

| Paquet | Licence |
| --- | --- |
| adler v1.0.2 | 0BSD OR MIT OR Apache-2.0 |
| adler2 v2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| adler32 v1.2.0 | Zlib |
| aho-corasick v1.1.5 | Unlicense OR MIT |
| alloc-no-stdlib v3.0.0 | BSD-3-Clause |
| alloc-stdlib v0.3.0 | BSD-3-Clause |
| anyhow v1.0.105 | MIT OR Apache-2.0 |
| arrayref v0.3.9 | BSD-2-Clause |
| arrayvec v0.7.9 | MIT OR Apache-2.0 |
| atty v0.2.14 | MIT |
| base64 v0.22.1 | MIT OR Apache-2.0 |
| base64 v0.23.1 | MIT OR Apache-2.0 |
| bitflags v1.3.2 | MIT/Apache-2.0 |
| bitflags v2.13.2 | MIT OR Apache-2.0 |
| bit-set v0.11.1 | Apache-2.0 OR MIT |
| bit-vec v0.10.2 | Apache-2.0 OR MIT |
| bit-vec v0.6.3 | MIT/Apache-2.0 |
| block-buffer v0.12.3 | MIT OR Apache-2.0 |
| brotli v9.1.6 | BSD-3-Clause AND MIT |
| brotli-decompressor v6.4.2 | BSD-3-Clause/MIT |
| bytemuck v1.25.2 | Zlib OR Apache-2.0 OR MIT |
| byteorder v1.5.1 | Unlicense OR MIT |
| byteorder-lite v0.1.0 | Unlicense OR MIT |
| bytes v1.12.2 | MIT |
| camino v1.2.6 | MIT OR Apache-2.0 |
| cargo_metadata v0.23.1 | MIT |
| cargo-platform v0.3.3 | MIT OR Apache-2.0 |
| cfb v0.14.0 | MIT |
| cfg-if v1.0.5 | MIT OR Apache-2.0 |
| clap v2.34.0 | MIT |
| color_quant v1.1.0 | MIT |
| const-oid v0.10.3 | Apache-2.0 OR MIT |
| cookie v0.18.4 | MIT OR Apache-2.0 |
| cpufeatures v0.3.2 | MIT OR Apache-2.0 |
| crc32fast v1.5.6 | MIT OR Apache-2.0 |
| crossbeam-channel v0.5.17 | MIT OR Apache-2.0 |
| crossbeam-deque v0.8.8 | MIT OR Apache-2.0 |
| crossbeam-epoch v0.9.21 | MIT OR Apache-2.0 |
| crossbeam-utils v0.8.23 | MIT OR Apache-2.0 |
| crypto-common v0.2.2 | MIT OR Apache-2.0 |
| cssparser v0.38.0 | MPL-2.0 |
| cssparser-macros v0.7.1 | MPL-2.0 |
| ctor v1.0.15 | Apache-2.0 OR MIT |
| darling v0.24.1 | MIT |
| darling_core v0.24.1 | MIT |
| darling_macro v0.24.1 | MIT |
| data-url v0.3.2 | MIT OR Apache-2.0 |
| deflate v0.8.6 | MIT/Apache-2.0 |
| deranged v0.5.9 | MIT OR Apache-2.0 |
| derive_more v2.1.1 | MIT |
| derive_more-impl v2.1.1 | MIT |
| digest v0.11.3 | MIT OR Apache-2.0 |
| dirs v7.0.0 | MIT OR Apache-2.0 |
| dirs-sys v0.5.0 | MIT OR Apache-2.0 |
| displaydoc v0.2.7 | MIT OR Apache-2.0 |
| dom_query v0.30.0 | MIT |
| dpi v0.1.2 | Apache-2.0 AND MIT |
| dtoa v1.0.11 | MIT OR Apache-2.0 |
| dtoa-short v0.3.5 | MPL-2.0 |
| dunce v1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| dyn-clone v1.0.20 | MIT OR Apache-2.0 |
| either v1.19.0 | MIT OR Apache-2.0 |
| equivalent v1.0.3 | Apache-2.0 OR MIT |
| erased-serde v0.4.12 | MIT OR Apache-2.0 |
| fastrand v2.5.0 | Apache-2.0 OR MIT |
| fdeflate v0.3.7 | MIT OR Apache-2.0 |
| flate2 v1.1.11 | MIT OR Apache-2.0 |
| flo_curves v0.3.1 | Apache-2.0 |
| float-cmp v0.9.0 | MIT |
| fnv v1.0.7 | Apache-2.0 / MIT |
| foldhash v0.2.0 | Zlib |
| form_urlencoded v1.2.3 | MIT OR Apache-2.0 |
| getrandom v0.3.4 | MIT OR Apache-2.0 |
| getrandom v0.4.4 | MIT OR Apache-2.0 |
| gif v0.11.4 | MIT/Apache-2.0 |
| glob v0.3.4 | MIT OR Apache-2.0 |
| hashbrown v0.12.3 | MIT OR Apache-2.0 |
| hashbrown v0.17.2 | MIT OR Apache-2.0 |
| heck v0.5.0 | MIT OR Apache-2.0 |
| html5ever v0.40.1 | MIT OR Apache-2.0 |
| http v1.6.0 | MIT OR Apache-2.0 |
| hybrid-array v0.4.16 | MIT OR Apache-2.0 |
| ico v0.6.0 | MIT |
| icu_collections v2.4.0 | Unicode-3.0 |
| icu_locale_core v2.4.0 | Unicode-3.0 |
| icu_normalizer v2.4.0 | Unicode-3.0 |
| icu_normalizer_data v2.4.0 | Unicode-3.0 |
| icu_properties v2.4.0 | Unicode-3.0 |
| icu_properties_data v2.4.0 | Unicode-3.0 |
| icu_provider v2.4.0 | Unicode-3.0 |
| ident_case v1.0.1 | MIT/Apache-2.0 |
| idna v1.1.0 | MIT OR Apache-2.0 |
| idna_adapter v1.2.2 | Apache-2.0 OR MIT |
| image v0.23.14 | MIT |
| image v0.25.10 | MIT OR Apache-2.0 |
| imagesize v0.13.0 | MIT |
| image-webp v0.2.5 | MIT OR Apache-2.0 |
| indexmap v1.9.3 | Apache-2.0 OR MIT |
| indexmap v2.15.0 | Apache-2.0 OR MIT |
| infer v0.22.0 | MIT |
| itertools v0.8.2 | MIT/Apache-2.0 |
| itoa v1.0.19 | MIT OR Apache-2.0 |
| jpeg-decoder v0.1.22 | MIT / Apache-2.0 |
| json-patch v5.0.0 | MIT/Apache-2.0 |
| jsonptr v0.8.2 | MIT OR Apache-2.0 |
| keyboard-types v0.8.3 | MIT OR Apache-2.0 |
| kurbo v0.11.3 | Apache-2.0 OR MIT |
| libc v0.2.191 | MIT OR Apache-2.0 |
| litemap v0.8.3 | Unicode-3.0 |
| lock_api v0.4.14 | MIT OR Apache-2.0 |
| log v0.4.35 | MIT OR Apache-2.0 |
| markup5ever v0.40.0 | MIT OR Apache-2.0 |
| memchr v2.8.4 | Unlicense OR MIT |
| mime v0.3.18 | MIT OR Apache-2.0 |
| miniz_oxide v0.3.7 | MIT |
| miniz_oxide v0.4.4 | MIT OR Zlib OR Apache-2.0 |
| miniz_oxide v0.8.9 | MIT OR Zlib OR Apache-2.0 |
| miniz_oxide v0.9.1 | MIT OR Zlib OR Apache-2.0 |
| moxcms v0.8.2 | BSD-3-Clause OR Apache-2.0 |
| muda v0.22.3 | Apache-2.0 OR MIT |
| new_debug_unreachable v1.0.6 | MIT |
| num-conv v0.2.2 | MIT OR Apache-2.0 |
| num-integer v0.1.47 | MIT OR Apache-2.0 |
| num-iter v0.1.46 | MIT OR Apache-2.0 |
| num-rational v0.3.2 | MIT OR Apache-2.0 |
| num-traits v0.2.19 | MIT OR Apache-2.0 |
| once_cell v1.21.4 | MIT OR Apache-2.0 |
| option-ext v0.2.0 | MPL-2.0 |
| parking_lot v0.12.5 | MIT OR Apache-2.0 |
| parking_lot_core v0.9.12 | MIT OR Apache-2.0 |
| pdf-writer v0.12.1 | MIT OR Apache-2.0 |
| percent-encoding v2.3.2 | MIT OR Apache-2.0 |
| phf v0.14.0 | MIT |
| phf_generator v0.14.0 | MIT |
| phf_macros v0.14.0 | MIT |
| phf_shared v0.14.0 | MIT |
| pico-args v0.5.0 | MIT |
| pin-project-lite v0.2.19 | Apache-2.0 OR MIT |
| plist v1.10.5 | MIT |
| png v0.16.8 | MIT OR Apache-2.0 |
| png v0.17.16 | MIT OR Apache-2.0 |
| png v0.18.1 | MIT OR Apache-2.0 |
| potential_utf v0.1.6 | Unicode-3.0 |
| powerfmt v0.2.1 | MIT OR Apache-2.0 |
| precomputed-hash v0.1.1 | MIT |
| proc-macro2 v1.0.107 | MIT OR Apache-2.0 |
| pxfm v0.2.2 | BSD-3-Clause OR Apache-2.0 |
| quick-error v2.0.1 | MIT/Apache-2.0 |
| quick-xml v0.42.0 | MIT |
| quote v1.0.47 | MIT OR Apache-2.0 |
| raw-window-handle v0.6.2 | MIT OR Apache-2.0 OR Zlib |
| rayon v1.12.0 | MIT OR Apache-2.0 |
| rayon-core v1.13.0 | MIT OR Apache-2.0 |
| regex v1.13.2 | MIT OR Apache-2.0 |
| regex-automata v0.4.19 | MIT OR Apache-2.0 |
| regex-syntax v0.8.12 | MIT OR Apache-2.0 |
| resvg v0.45.1 | Apache-2.0 OR MIT |
| rfd v0.18.0 | MIT |
| rgb v0.8.53 | MIT |
| roots v0.0.6 | BSD-2-Clause |
| roxmltree v0.20.0 | MIT OR Apache-2.0 |
| rustc-hash v2.1.5 | Apache-2.0 OR MIT |
| ryu v1.0.23 | Apache-2.0 OR BSL-1.0 |
| same-file v1.0.6 | Unlicense/MIT |
| schemars v0.8.22 | MIT |
| schemars_derive v0.8.22 | MIT |
| scoped_threadpool v0.1.9 | MIT |
| scopeguard v1.2.0 | MIT OR Apache-2.0 |
| selectors v0.41.0 | MPL-2.0 |
| semver v1.0.28 | MIT OR Apache-2.0 |
| serde v1.0.230 | MIT OR Apache-2.0 |
| serde_core v1.0.230 | MIT OR Apache-2.0 |
| serde_derive v1.0.230 | MIT OR Apache-2.0 |
| serde_derive_internals v0.29.1 | MIT OR Apache-2.0 |
| serde_json v1.0.157 | MIT OR Apache-2.0 |
| serde_repr v0.1.21 | MIT OR Apache-2.0 |
| serde_spanned v1.1.3 | MIT OR Apache-2.0 |
| serde_with v3.25.0 | MIT OR Apache-2.0 |
| serde_with_macros v3.25.0 | MIT OR Apache-2.0 |
| serde-untagged v0.1.9 | MIT OR Apache-2.0 |
| serialize-to-javascript v0.1.2 | MIT OR Apache-2.0 |
| serialize-to-javascript-impl v0.1.2 | MIT OR Apache-2.0 |
| servo_arc v0.5.0 | MIT OR Apache-2.0 |
| sha2 v0.11.3 | MIT OR Apache-2.0 |
| simd-adler32 v0.3.10 | MIT |
| simplecss v0.2.2 | Apache-2.0 OR MIT |
| siphasher v1.0.5 | MIT OR Apache-2.0 |
| smallvec v1.16.7 | MIT OR Apache-2.0 |
| stable_deref_trait v1.2.1 | MIT OR Apache-2.0 |
| strict-num v0.1.1 | MIT |
| string_cache v0.11.0 | MIT OR Apache-2.0 |
| strsim v0.11.1 | MIT |
| strsim v0.8.0 | MIT |
| svg2pdf v0.13.0 | MIT OR Apache-2.0 |
| svgtypes v0.15.3 | Apache-2.0 OR MIT |
| syn v2.0.119 | MIT OR Apache-2.0 |
| syn v3.0.10 | MIT OR Apache-2.0 |
| synstructure v0.14.0 | MIT |
| tao v0.38.0 | Apache-2.0 |
| tauri v2.13.1 | Apache-2.0 OR MIT |
| tauri-codegen v2.8.1 | Apache-2.0 OR MIT |
| tauri-macros v2.8.1 | Apache-2.0 OR MIT |
| tauri-plugin-dialog v2.9.0 | Apache-2.0 OR MIT |
| tauri-plugin-fs v2.8.0 | Apache-2.0 OR MIT |
| tauri-runtime v2.13.1 | Apache-2.0 OR MIT |
| tauri-runtime-wry v2.14.0 | Apache-2.0 OR MIT |
| tauri-utils v2.11.1 | Apache-2.0 OR MIT |
| tendril v0.5.1 | MIT OR Apache-2.0 |
| textwrap v0.11.0 | MIT |
| thiserror v2.0.21 | MIT OR Apache-2.0 |
| thiserror-impl v2.0.21 | MIT OR Apache-2.0 |
| tiff v0.6.1 | MIT |
| time v0.3.55 | MIT OR Apache-2.0 |
| time-core v0.1.9 | MIT OR Apache-2.0 |
| time-macros v0.2.32 | MIT OR Apache-2.0 |
| tiny-skia v0.11.4 | BSD-3-Clause |
| tiny-skia-path v0.11.4 | BSD-3-Clause |
| tinystr v0.8.5 | Unicode-3.0 |
| tokio v1.54.2 | MIT |
| toml v1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_datetime v1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_parser v1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_writer v1.2.0+spec-1.1.0 | MIT OR Apache-2.0 |
| typeid v1.0.3 | MIT OR Apache-2.0 |
| typenum v1.20.1 | MIT OR Apache-2.0 |
| unicode-ident v1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-segmentation v1.14.0 | MIT OR Apache-2.0 |
| unicode-width v0.1.14 | MIT OR Apache-2.0 |
| url v2.5.9 | MIT OR Apache-2.0 |
| urlpattern v0.6.0 | MIT |
| usvg v0.45.1 | Apache-2.0 OR MIT |
| utf_types v1.0.0 | Apache-2.0 OR MIT |
| utf8_iter v1.1.0 | Apache-2.0 OR MIT |
| uuid v1.29.3 | Apache-2.0 OR MIT |
| vec_map v0.8.2 | MIT/Apache-2.0 |
| vectorisateur v0.4.0 (E:\Documents\fab2dev\voodooengine\src-tauri) | MIT OR Apache-2.0 |
| visioncortex v0.8.10 | MIT OR Apache-2.0 |
| vtracer v0.6.5 | MIT OR Apache-2.0 |
| walkdir v2.5.1 | Unlicense/MIT |
| web_atoms v0.3.0 | MIT OR Apache-2.0 |
| web-time v1.1.0 | MIT OR Apache-2.0 |
| webview2-com v0.39.1 | MIT |
| webview2-com-macros v0.8.1 | MIT |
| webview2-com-sys v0.39.1 | MIT |
| weezl v0.1.12 | MIT OR Apache-2.0 |
| winapi v0.3.9 | MIT/Apache-2.0 |
| winapi-util v0.1.11 | Unlicense OR MIT |
| windows v0.62.2 | MIT OR Apache-2.0 |
| windows-collections v0.3.2 | MIT OR Apache-2.0 |
| windows-core v0.62.2 | MIT OR Apache-2.0 |
| windows-future v0.3.2 | MIT OR Apache-2.0 |
| windows-implement v0.60.2 | MIT OR Apache-2.0 |
| windows-interface v0.59.3 | MIT OR Apache-2.0 |
| windows-link v0.101.0 | MIT OR Apache-2.0 |
| windows-link v0.2.1 | MIT OR Apache-2.0 |
| windows-numerics v0.3.1 | MIT OR Apache-2.0 |
| windows-result v0.4.1 | MIT OR Apache-2.0 |
| windows-strings v0.5.1 | MIT OR Apache-2.0 |
| windows-sys v0.101.0 | MIT OR Apache-2.0 |
| windows-sys v0.61.2 | MIT OR Apache-2.0 |
| windows-threading v0.2.1 | MIT OR Apache-2.0 |
| windows-version v0.1.7 | MIT OR Apache-2.0 |
| window-vibrancy v0.8.1 | Apache-2.0 OR MIT |
| winnow v1.0.5 | MIT |
| writeable v0.6.4 | Unicode-3.0 |
| wry v0.58.2 | Apache-2.0 OR MIT |
| xmlwriter v0.1.0 | MIT |
| yoke v0.8.4 | Unicode-3.0 |
| yoke-derive v0.8.4 | Unicode-3.0 |
| zerofrom v0.1.8 | Unicode-3.0 |
| zerofrom-derive v0.1.8 | Unicode-3.0 |
| zerotrie v0.2.5 | Unicode-3.0 |
| zerovec v0.11.9 | Unicode-3.0 |
| zerovec-derive v0.11.7 | Unicode-3.0 |
| zmij v1.0.23 | MIT |
| zune-core v0.5.5 | MIT OR Apache-2.0 OR Zlib |
| zune-jpeg v0.5.17 | MIT OR Apache-2.0 OR Zlib |

## Ligne de commande et version Mac (0.6)

Aucune brique nouvelle : la ligne de commande (`vectorisateur-cli`) n'utilise que les briques ci-dessus, sans bibliothèque de lecture des options. La version Mac utilise les mêmes briques (Tauri y passe par WKWebView, le navigateur intégré de macOS). Les archives macOS des deux IA ont été vérifiées le 2026-12-19 (empreintes dans `src-tauri/src/ia.rs`).
