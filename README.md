<p align="center">
  <img src="icone/A-courbe.svg" width="112" height="112" alt="Logo du Vectorisateur : une courbe blanche et ses poignées rouges sur fond sombre">
</p>

<h1 align="center">Vectorisateur</h1>

Petite application Windows gratuite qui transforme une image (logo, dessin, image d'anime) en **dessin vectoriel**, net à n'importe quelle taille.

- Tout se passe sur l'ordinateur : **aucune image n'est envoyée sur internet**, pas de compte, pas d'abonnement.
- Installateur d'environ 2 Mo, sans droits d'administrateur.
- Windows 10 et 11, 64 bits.

> Version actuelle : **0.5 (version d'essai)**. Tracé, choix du lissage, choix des couleurs (pastilles), agrandissement par IA (module optionnel) et exports SVG, PNG et PDF à la taille de l'image d'origine fonctionnent. Le retrait du fond et l'aperçu sur t-shirt arrivent dans les étapes suivantes.

---

## Installer

1. Double-cliquer sur `Vectorisateur_0.5.0_x64-setup.exe` (dossier `livraison`).
2. Windows affichera sans doute **« Windows a protégé votre ordinateur »** : l'application n'a pas de signature payante. Cliquer sur **« Informations complémentaires »**, puis **« Exécuter quand même »**.
3. L'application apparaît dans le menu Démarrer sous le nom **Vectorisateur**.

La toute première ouverture peut prendre une trentaine de secondes : l'antivirus de Windows examine le programme nouveau. Les ouvertures suivantes sont immédiates.

Si WebView2 (l'affichage de Windows) manque, l'installateur le télécharge : il faut alors internet une fois. Il est déjà présent sur Windows 10 et 11 à jour.

Pour désinstaller : Paramètres de Windows → Applications → Vectorisateur → Désinstaller. L'installateur et le désinstallateur portent l'icône de l'application.

## Utiliser

1. **Déposer** une image dans la fenêtre, la **coller** (Ctrl + V), ou cliquer sur **« Choisir une image… »**. Formats acceptés : PNG, JPG, WEBP, BMP.
2. L'original s'affiche à gauche, le résultat vectorisé à droite. Le damier montre les zones transparentes.
3. À droite, on lit :
   - **Type détecté** : *Logo / aplats* (peu de couleurs franches) ou *Illustration* (beaucoup de nuances). L'application choisit seule la bonne méthode.
   - **Couleurs** : le nombre de couleurs gardées sur le nombre trouvé (« 46 sur 48 »).
   - **Formes** et **temps du tracé**.
4. **Lissage** : *Faible*, *Moyen* (par défaut) ou *Fort*. Plus fort = contours plus doux et moins de petites taches, au prix de quelques petits détails. Le résultat se met à jour tout seul.
5. **Couleurs** : une pastille par couleur du résultat (jusqu'à 48 pour une illustration). Au survol, la pastille donne sa teinte et la part de l'image qu'elle couvre.
   - **Un clic retire la couleur** : ses zones prennent la couleur restante la plus proche, et l'image est retracée. La pastille apparaît barrée.
   - **Un autre clic la remet.** « Remettre toutes les couleurs » annule tous les retraits.
   - Changer de lissage ou d'IA remet toutes les couleurs (elles changent un peu d'un réglage à l'autre).
   - Attention au **fond** : le retirer le remplace par la couleur restante la plus proche (souvent le noir), il ne devient pas transparent.
6. **Agrandissement IA** (section repliable, en option) : voir plus bas.
7. **Enregistrer** :
   - **Format** : *SVG* (vectoriel, pour les logiciels de dessin), *PNG* (image) ou *PDF* (vectoriel).
   - Le fichier garde **la taille de l'image d'origine** (par exemple 735 × 1 002 pixels). Le SVG et le PDF étant vectoriels, ils peuvent ensuite être agrandis sans perte dans le logiciel d'impression.
   - **« Enregistrer en … »** ouvre la fenêtre « Enregistrer sous » de Windows. Une notification confirme l'enregistrement et indique où se trouve le fichier.
8. **« ↺ Nouvelle image »** (en haut à droite) vide la fenêtre pour repartir de zéro.

Le SVG et le PDF s'ouvrent dans Chrome, Edge, Firefox, Inkscape, Illustrator, Affinity, etc. Le PDF est mis en page à 96 points par pouce (une image de 736 pixels donne une page de 19,5 cm, comme l'outil de Printoclock).

## Agrandissement par IA (module optionnel)

Pour les petites images, une IA peut agrandir l'image ×2 avant le tracé en reconstruisant des contours nets. Deux modèles entraînés sur des dessins d'anime sont proposés :

- **Real-CUGAN** (bilibili) : fidèle au dessin, retouche le moins possible.
- **Real-ESRGAN** (xinntao) : résultat plus lisse.

Le modèle choisi se télécharge **une seule fois**, à la demande (environ 44 Mo téléchargés depuis la page officielle du modèle, environ 15 Mo gardés sur le disque). L'empreinte du fichier téléchargé est vérifiée. **Les images ne quittent jamais l'ordinateur.** Un lien permet de retirer le modèle pour libérer la place.

**Adapté aux PC modestes.** L'application détecte la carte graphique et la mémoire, et choisit ses réglages :

| Profil | PC concerné | Réglages |
| --- | --- | --- |
| Puissant | carte graphique avec au moins ~4 Go | tuiles automatiques, modèle Real-ESRGAN complet, images jusqu'à 1 600 px |
| Moyen | petite carte graphique, ou puce intégrée avec au moins 8 Go de mémoire | tuiles de 200 px, modèle Real-ESRGAN léger, images jusqu'à 1 200 px |
| Modeste | le reste | tuiles de 64 px, modèle léger, un seul fil de calcul, images jusqu'à 1 200 px ; sans aucune carte graphique : Real-CUGAN seul, sur le processeur, tuiles de 192 px, images jusqu'à 800 px (Real-ESRGAN a besoin d'une carte graphique) |

- La case **« Mode économe (PC modeste) »** force le profil modeste.
- Si la carte graphique refuse (pilote trop ancien, mémoire insuffisante), l'application réessaie avec des tuiles plus petites, puis sur le processeur (Real-CUGAN). Si rien ne marche, le tracé se fait sans IA et un message le dit.
- Une image déjà plus grande que la limite du profil n'est pas confiée à l'IA : elle n'en a pas besoin.
- Les deux programmes fonctionnent avec Vulkan, présent sur les cartes NVIDIA, AMD et Intel récentes avec des pilotes à jour.

## Comment ça marche

1. **Préparation.** Un lissage qui respecte les bords (filtre bilatéral) efface le grain à l'intérieur des zones sans toucher aux contours. Puis une petite image est agrandie (jusqu'à environ 1 600 pixels de côté) puis très légèrement lissée. Ainsi le tracé ne suit plus l'escalier des pixels et les défauts du JPG s'effacent.
2. **Choix de la méthode.**
   - *Logo / aplats* : l'application retrouve les vraies couleurs du dessin en les mesurant comme l'œil les perçoit (espace de couleurs Lab), en ignorant les mélanges des bords. Chaque point prend ensuite la couleur franche la plus proche : pas de liseré gris, bords placés au demi-pixel.
   - *Illustration* :
     - **Traits à part** : les traits sombres et fins (contour des yeux, mèches) sont repérés, effacés de l'image des couleurs, puis tracés à part et posés par-dessus. Ils restent nets au lieu de se fondre dans les taches de couleur.
     - **Palette de 48 couleurs au plus**, où les petites zones distinctes (bouche, nez) comptent davantage, pour qu'elles obtiennent leur propre couleur.
3. **Lissage des contours.** Une fois les couleurs fixées, chaque point prend la couleur la plus présente autour de lui : les petites bosses et les marches d'escalier le long des bords disparaissent (1, 2 ou 3 passes selon le niveau de lissage).
4. **Tracé** avec VTracer, puis remise à la taille de l'image d'origine.

Exemple mesuré sur un logo 3 couleurs de 736 × 736 pixels : 3 couleurs, 66 formes, 1,7 s (la référence Printoclock donne 3 couleurs et 76 formes).

## Limites connues (version 0.5)

| Point | Objectif du cahier | Mesuré aujourd'hui |
| --- | --- | --- |
| Poids de l'installateur | < 15 Mo | **2,2 Mo** ✔ (module d'IA à part, à la demande) |
| Ouverture | < 2 s | 0,1 s ✔, mais ~27 s la toute première fois (antivirus) |
| Logo ~1 000 × 1 000 | aperçu < 1 s | **1,8 s** ✘ (à accélérer) |
| Illustration 735 × 1 002 (lissage moyen) | — | 3,8 s, 5 860 formes, SVG de 2,8 Mo (0.4 : 4,2 s, 7 460 formes, 3,2 Mo) |
| Taille des exports | taille d'origine | **exacte** (735 × 1 002 px vérifiés sur PNG et SVG) ✔ |

- **IA mesurée sur un seul PC** (RTX 4060) : 1,3 à 3,8 s par image avec la carte graphique ; **23 s** pour le logo 736 × 736 sur le processeur seul (i7 8 cœurs). Sur un vrai PC modeste, le temps n'a pas été mesuré : sans carte graphique, compter probablement bien plus.
- Le choix automatique *aplats / illustration* n'a été réglé que sur deux images. Il sera vérifié sur la série d'essais de 20 images.
- Le fond de l'image est gardé (il n'est pas encore rendu transparent) : l'option « retirer le fond » vient à l'étape 2.
- Les traits et la palette des illustrations ont été réglés sur **une seule image d'anime**, aux traits doux : à vérifier sur des images aux traits noirs francs (série d'essais).
- Avec le lissage *Moyen*, la bouche de l'image d'essai est simplifiée en deux petits traits ; *Faible* garde mieux sa forme.
- Pas encore d'aperçu sur t-shirt, d'alerte « détails trop fins », ni de version anglaise.
- Le fond est exporté tel quel dans le PNG : tant que le retrait du fond n'existe pas, un fond blanc ou gris s'imprimera.
- Les photos ne sont pas le but de l'application : elles perdent leur réalisme une fois vectorisées.

---

## Pour construire l'application (développeurs)

Pour contribuer au projet, lis d'abord les règles dans [CONTRIBUTING.md](CONTRIBUTING.md).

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
cargo run --release --example banc -- ../essais/sorties ../essais/etalons/file-2.jpeg 500,320,90,80 "moyen:niveau=2" "fort:niveau=3" "illus:mode=illustration"
```

`X,Y,L,H` est la zone à agrandir (en pixels de l'image d'origine). Une variante s'écrit `nom` ou `nom:cle=valeur,cle=valeur`, avec les clés de `Reglages` dans `src-tauri/src/moteur.rs`. La clé `niveau=1|2|3` part du niveau de lissage correspondant.

### Organisation

| Dossier / fichier | Contenu |
| --- | --- |
| `ui/` | La fenêtre : `index.html`, `style.css`, `main.js` (sans framework) |
| `src-tauri/src/moteur.rs` | Préparation de l'image, choix de la méthode, appel de VTracer |
| `src-tauri/src/couleurs.rs` | Réduction des couleurs en Lab, retrait des couleurs de bord, lissage des contours |
| `src-tauri/src/traits.rs` | Traits de contour des illustrations : repérage, effacement, couche à part |
| `src-tauri/src/export.rs` | Exports SVG, PNG et PDF à la taille d'origine |
| `src-tauri/src/ia.rs` | Module d'IA : téléchargement vérifié, détection du PC, profils, agrandissement |
| `src-tauri/src/lib.rs` | Commandes appelées par la fenêtre (tracer, enregistrer) |
| `src-tauri/examples/banc.rs` | Banc d'essai en ligne de commande |
| `src-tauri/examples/export.rs` | Essai des trois exports sur un SVG |
| `src-tauri/tauri.conf.json` | Fenêtre, installateur, icône |
| `icone/` | Propositions d'icône (A retenue) |
| `essais/` | Images d'essai et étalons : **hors suivi git** (images personnelles) |
| `livraison/` | Installateur à envoyer : hors suivi git |
| `LICENCES.md` | Licence de chaque brique (aucune GPL) |
| `Cahier des charges - Vectorisateur v3.md` | Le cahier des charges |
| `CLAUDE.md` | Consignes et décisions du projet |

### Briques principales

Tauri 2 (fenêtre et installateur), VTracer 0.6.5 (tracé), image (lecture des images), tauri-plugin-dialog (fenêtre « Enregistrer sous »), resvg (export PNG), svg2pdf (export PDF), sha2 et windows (module d'IA). Toutes sous licence MIT ou Apache 2.0 : voir `LICENCES.md`.
