# Vectorisateur

Petite application Windows gratuite qui transforme une image (logo, dessin, image d'anime) en **dessin vectoriel**, net à n'importe quelle taille, pour l'impression sur t-shirt (DTF en priorité).

- Tout se passe sur l'ordinateur : **aucune image n'est envoyée sur internet**, pas de compte, pas d'abonnement.
- Installateur de moins de 2 Mo, sans droits d'administrateur.
- Windows 10 et 11, 64 bits.

> Version actuelle : **0.2 (version d'essai)**. Le tracé et la fenêtre de base fonctionnent. Les exports à la taille réelle (PDF, PNG 300 ppp), l'aperçu sur t-shirt et les réglages fins arrivent dans les étapes suivantes.

---

## Installer

1. Double-cliquer sur `Vectorisateur_0.2.0_x64-setup.exe` (dossier `livraison`).
2. Windows affichera sans doute **« Windows a protégé votre ordinateur »** : l'application n'a pas de signature payante. Cliquer sur **« Informations complémentaires »**, puis **« Exécuter quand même »**.
3. L'application apparaît dans le menu Démarrer sous le nom **Vectorisateur**.

La toute première ouverture peut prendre une trentaine de secondes : l'antivirus de Windows examine le programme nouveau. Les ouvertures suivantes sont immédiates.

Si WebView2 (l'affichage de Windows) manque, l'installateur le télécharge : il faut alors internet une fois. Il est déjà présent sur Windows 10 et 11 à jour.

Pour désinstaller : Paramètres de Windows → Applications → Vectorisateur → Désinstaller.

## Utiliser

1. **Déposer** une image dans la fenêtre, la **coller** (Ctrl + V), ou cliquer sur **« Choisir une image… »**. Formats acceptés : PNG, JPG, WEBP, BMP.
2. L'original s'affiche à gauche, le résultat vectorisé à droite. Le damier montre les zones transparentes.
3. À droite, on lit :
   - **Type détecté** : *Logo / aplats* (peu de couleurs franches) ou *Illustration* (beaucoup de nuances). L'application choisit seule la bonne méthode.
   - **Couleurs** : le nombre de couleurs du résultat (utile en sérigraphie ou en flocage, où chaque couleur coûte un passage).
   - **Formes** et **temps du tracé**.
4. **« Enregistrer le SVG »** ouvre la fenêtre « Enregistrer sous » de Windows. Une notification confirme l'enregistrement et indique où se trouve le fichier.
5. **« ↺ Nouvelle image »** (en haut à droite) vide la fenêtre pour repartir de zéro.

Le fichier SVG s'ouvre dans Chrome, Edge, Firefox, Inkscape, Illustrator, Affinity, etc.

## Comment ça marche

1. **Préparation.** Une petite image est agrandie (jusqu'à environ 1 600 pixels de côté) puis très légèrement lissée. Ainsi le tracé ne suit plus l'escalier des pixels et les défauts du JPG s'effacent.
2. **Choix de la méthode.**
   - *Logo / aplats* : l'application retrouve les vraies couleurs du dessin en les mesurant comme l'œil les perçoit (espace de couleurs Lab), en ignorant les mélanges des bords. Chaque point prend ensuite la couleur franche la plus proche : pas de liseré gris, bords placés au demi-pixel.
   - *Illustration* : les nuances sont gardées par le moteur de tracé, pour ne pas perdre les yeux, la bouche ou les ombres.
3. **Tracé** avec VTracer, puis remise à la taille de l'image d'origine.

Exemple mesuré sur un logo 3 couleurs de 736 × 736 pixels : 3 couleurs, 66 formes, 1,7 s (la référence Printoclock donne 3 couleurs et 76 formes).

## Limites connues (version 0.2)

| Point | Objectif du cahier | Mesuré aujourd'hui |
| --- | --- | --- |
| Poids de l'installateur | < 15 Mo | **1,7 Mo** ✔ |
| Ouverture | < 2 s | 0,1 s ✔, mais ~27 s la toute première fois (antivirus) |
| Logo ~1 000 × 1 000 | aperçu < 1 s | **1,7 s** ✘ (à accélérer) |
| Illustration 735 × 1 002 | — | 5,5 s, 10 000 formes, SVG de 4,4 Mo |

- Le choix automatique *aplats / illustration* n'a été réglé que sur deux images. Il sera vérifié sur la série d'essais de 20 images.
- Le fond de l'image est gardé (il n'est pas encore rendu transparent) : l'option « retirer le fond » vient à l'étape 2.
- Pas encore d'export PDF ni PNG, pas de réglages manuels, pas de version anglaise.
- Les photos ne sont pas le but de l'application : elles perdent leur réalisme une fois vectorisées.

---

## Pour construire l'application (développeurs)

### Outils nécessaires

- **Rust** (stable, chaîne `x86_64-pc-windows-msvc`) : installé avec rustup.
- **Outils C++ de Microsoft** : Visual Studio ou *Build Tools*, avec la charge « Développement Desktop en C++ ».
- **Node.js** (pour l'outil Tauri en ligne de commande).
- WebView2 (déjà présent sur Windows 10/11 à jour).

### Commandes

```sh
npm install                  # installe l'outil Tauri (une fois)
npx tauri build              # construit l'application et l'installateur
```

L'installateur est produit dans `src-tauri/target/release/bundle/nsis/`. La première construction prend environ 6 minutes, les suivantes 2 à 3 minutes.

### Banc d'essai (sans fenêtre)

Il trace une image avec plusieurs jeux de réglages et fabrique une planche de comparaison : vue entière et zone agrandie à 800 %.

```sh
cd src-tauri
cargo run --release --example banc -- SORTIE IMAGE X,Y,L,H VARIANTE...
# exemple :
cargo run --release --example banc -- ../essais/sorties ../essais/etalons/file-2.jpeg 500,320,90,80 auto "illus:mode=illustration"
```

`X,Y,L,H` est la zone à agrandir (en pixels de l'image d'origine). Une variante s'écrit `nom` ou `nom:cle=valeur,cle=valeur`, avec les clés de `Reglages` dans `src-tauri/src/moteur.rs`.

### Organisation

| Dossier / fichier | Contenu |
| --- | --- |
| `ui/` | La fenêtre : `index.html`, `style.css`, `main.js` (sans framework) |
| `src-tauri/src/moteur.rs` | Préparation de l'image, choix de la méthode, appel de VTracer |
| `src-tauri/src/couleurs.rs` | Réduction des couleurs en Lab, retrait des couleurs de bord |
| `src-tauri/src/lib.rs` | Commandes appelées par la fenêtre (tracer, enregistrer) |
| `src-tauri/examples/banc.rs` | Banc d'essai en ligne de commande |
| `src-tauri/tauri.conf.json` | Fenêtre, installateur, icône |
| `icone/` | Propositions d'icône (A retenue) |
| `essais/` | Images d'essai et étalons : **hors suivi git** (images personnelles) |
| `livraison/` | Installateur à envoyer : hors suivi git |
| `LICENCES.md` | Licence de chaque brique (aucune GPL) |
| `Cahier des charges - Vectorisateur v3.md` | Le cahier des charges |
| `CLAUDE.md` | Consignes et décisions du projet |

### Briques principales

Tauri 2 (fenêtre et installateur), VTracer 0.6.5 (tracé), image (lecture des images), tauri-plugin-dialog (fenêtre « Enregistrer sous »). Toutes sous licence MIT ou Apache 2.0 : voir `LICENCES.md`.
