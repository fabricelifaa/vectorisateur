<p align="center">
  <img src="icone/A-courbe.svg" width="112" height="112" alt="Logo du Vectorisateur : une courbe blanche et ses poignées rouges sur fond sombre">
</p>

<h1 align="center">Vectorisateur</h1>

Petite application gratuite pour **Windows et Mac** qui transforme une image (logo, dessin, image d'anime) en **dessin vectoriel**, net à n'importe quelle taille.

- Tout se passe sur l'ordinateur : **aucune image n'est envoyée sur internet**, pas de compte, pas d'abonnement.
- Installateur d'environ 2,5 Mo, sans droits d'administrateur.
- **Application Windows sans certificat** (non signée) : Windows affiche un avertissement à l'installation (voir « Installer »).
- **Windows** 10 et 11, 64 bits.
- **macOS**, Mac à puce Apple (M1 et suivants) : voir « Version Mac ».
- **Téléchargement** : [page des versions](https://github.com/fabricelifaa/vectorisateur/releases), `.exe` pour Windows, `.dmg` pour Mac.
- Avec une **ligne de commande** (`vectorisateur-cli`) pour traiter des images sans ouvrir la fenêtre.

> Version actuelle : **0.7 (version d'essai)**. Tracé, retrait automatique du fond, choix du lissage, choix des couleurs (pastilles), ligne de commande, agrandissement par IA (module optionnel) et exports SVG, PNG (jusqu'à 4 fois plus grand) et PDF fonctionnent. L'aperçu sur t-shirt arrive dans les étapes suivantes.

---

## Installer

Sur Mac, voir « Version Mac ». Sur Windows :

1. Télécharger `Vectorisateur_…_x64-setup.exe` (la version la plus récente) depuis la [page des versions](https://github.com/fabricelifaa/vectorisateur/releases), puis double-cliquer dessus.
2. Windows affichera sans doute **« Windows a protégé votre ordinateur »**, avec la mention « Éditeur inconnu » : l'application est **sans certificat** (pas de signature numérique, car elle est payante). Cliquer sur **« Informations complémentaires »**, puis **« Exécuter quand même »**.
3. L'application apparaît dans le menu Démarrer sous le nom **Vectorisateur**.

La toute première ouverture peut prendre une trentaine de secondes : l'antivirus de Windows examine le programme nouveau. Les ouvertures suivantes sont immédiates.

Si WebView2 (l'affichage de Windows) manque, l'installateur le télécharge : il faut alors internet une fois. Il est déjà présent sur Windows 10 et 11 à jour.

Pour désinstaller : Paramètres de Windows → Applications → Vectorisateur → Désinstaller. L'installateur et le désinstallateur portent l'icône de l'application.

## Utiliser

1. **Déposer** une image dans la fenêtre, la **coller** (Ctrl + V), ou cliquer sur **« Choisir une image… »**. Formats acceptés : PNG, JPG, WEBP, BMP.
2. L'original s'affiche à gauche, le résultat vectorisé à droite. Le damier montre les zones transparentes.
3. À droite, on lit :
   - **Type détecté** : *Logo / aplats* (peu de couleurs franches) ou *Illustration* (beaucoup de nuances). L'application choisit seule la bonne méthode.
   - **Couleurs** : le nombre de couleurs gardées sur le nombre trouvé (« 94 sur 96 »).
   - **Fond** : retiré, déjà transparent, ou gardé.
   - **Formes** et **temps du tracé**.
4. **Fond de l'image** :
   - *Retiré* (par défaut) : le dessin vectorisé n'a pas de fond. Les zones de la même couleur enfermées dans le dessin (blanc des yeux, chemise) sont gardées.
   - *Retiré, trous compris* : retire aussi ces zones enfermées (centre d'un O, par exemple).
   - *Gardé* : laisse l'image telle quelle.
   - Le fond doit être uni ou en dégradé régulier. Un décor ou une photo n'est pas retiré, et un message le dit.
5. **Lissage** : *Faible*, *Moyen* (par défaut) ou *Fort*. Plus fort = contours plus doux et moins de petites taches, au prix de quelques petits détails. Le résultat se met à jour tout seul.
6. **Couleurs** : une pastille par couleur du résultat (jusqu'à 96 pour une illustration). Au survol, la pastille donne sa teinte et la part de l'image qu'elle couvre.
   - **Un clic retire la couleur** : ses zones prennent la couleur restante la plus proche, et l'image est retracée. La pastille apparaît barrée.
   - **Un autre clic la remet.** « Remettre toutes les couleurs » annule tous les retraits.
   - Changer de lissage, de fond ou d'IA remet toutes les couleurs (elles changent un peu d'un réglage à l'autre).
   - Pour enlever le **fond**, utiliser le réglage « Fond de l'image » : une pastille retirée est remplacée par une autre couleur, elle ne devient pas transparente.
7. **Agrandissement IA** (section repliable, en option) : voir plus bas.
8. **Enregistrer** :
   - **Format** : *SVG* (vectoriel, pour les logiciels de dessin), *PNG* (image) ou *PDF* (vectoriel).
   - **Taille du PNG** : 4 fois l'image d'origine (par défaut), 2 fois, ou taille d'origine. Il est redessiné depuis le tracé, donc net (8 000 pixels de côté au plus).
   - Le SVG et le PDF gardent **la taille de l'image d'origine** ; vectoriels, ils s'agrandissent ensuite sans perte.
   - **« Enregistrer en … »** ouvre la fenêtre « Enregistrer sous » de Windows. Une notification confirme l'enregistrement et indique où se trouve le fichier.
9. **« ↺ Nouvelle image »** (en haut à droite) vide la fenêtre pour repartir de zéro.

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

## Ligne de commande

L'installateur Windows installe aussi **`vectorisateur-cli`**, pour traiter des images sans ouvrir la fenêtre (une seule ou tout un dossier, dans un script…). Les réglages sont les mêmes que dans la fenêtre.

Après l'installation, ouvrir un **nouveau** terminal (PowerShell, Invite de commandes ou Terminal Windows) : la commande est connue partout.

```sh
vectorisateur-cli logo.png                          # logo-vectorise.svg, à côté de l'image
vectorisateur-cli logo.png -f svg,png,pdf           # les trois formats d'un coup
vectorisateur-cli *.jpg -o vectorises -l fort       # toutes les images JPG, lissage fort, dans « vectorises »
vectorisateur-cli mes-images                         # toutes les images du dossier « mes-images »
vectorisateur-cli logo.png --fond garder            # laisse le fond (il est retiré par défaut)
vectorisateur-cli logo.png --couleurs               # liste les couleurs trouvées (rien n'est enregistré)
vectorisateur-cli logo.png -r "#da2221"             # retire une couleur (ses zones prennent la plus proche)
vectorisateur-cli anime.jpg --ia cugan              # agrandissement par IA avant le tracé
vectorisateur-cli --installer-ia cugan              # télécharge le modèle d'IA (une fois)
vectorisateur-cli --aide                            # toutes les options
```

| Option | Rôle |
| --- | --- |
| `-f`, `--format` | `svg`, `png` ou `pdf`, plusieurs séparés par des virgules (défaut : `svg`) |
| `-o`, `--sortie` | dossier où enregistrer (défaut : à côté de l'image) |
| `--fond` | `retirer` (défaut), `trous` (aussi les zones enfermées de la couleur du fond) ou `garder` |
| `--taille` | PNG `1`, `2` ou `4` fois plus grand que l'image (défaut : `4`) |
| `-l`, `--lissage` | `faible`, `moyen` ou `fort` (défaut : `moyen`) |
| `-r`, `--retirer` | couleurs à retirer, comme `"#da2221,#f1f1f1"` (les valeurs données par `--couleurs`) |
| `-c`, `--couleurs` | affiche les couleurs trouvées et leur part de l'image, sans rien enregistrer |
| `--ia` | `cugan` ou `esrgan` : agrandissement par IA (module installé depuis la fenêtre ou avec `--installer-ia`) |
| `--econome` | réglages d'IA pour ordinateur modeste |
| `--installer-ia` | télécharge le modèle d'IA indiqué, puis continue (ou s'arrête s'il n'y a pas d'image) |

- Le fichier porte le nom de l'image suivi de `-vectorise` (`logo.png` → `logo-vectorise.svg`). Un fichier du même nom est remplacé.
- La commande affiche pour chaque image : taille, type détecté, couleurs, formes et temps, puis les fichiers écrits.
- Code de sortie : 0 si tout s'est bien passé, 1 si une image au moins a échoué, 2 si la commande est mal écrite.
- La ligne de commande partage le module d'IA de la fenêtre : un modèle installé d'un côté sert de l'autre.
- La désinstallation retire la commande et la retire du « Path » de Windows (la liste des dossiers où Windows cherche les commandes). Les autres entrées du « Path » ne sont pas touchées.

## Version Mac (MacBook)

**Disponible** pour les Mac à puce Apple (M1 et suivants). Elle ne fonctionne pas sur les Mac Intel.

1. Télécharger `Vectorisateur_…_aarch64.dmg` (la version la plus récente) depuis la [page des versions](https://github.com/fabricelifaa/vectorisateur/releases).
2. L'ouvrir, puis glisser **Vectorisateur** dans le dossier **Applications**.
3. À la première ouverture, macOS la bloque, car elle n'a pas de signature Apple payante : aller dans **Réglages Système → Confidentialité et sécurité**, puis cliquer sur **« Ouvrir quand même »** (une seule fois).

Ce qu'elle contient :

- même fenêtre, même moteur, mêmes exports ;
- module d'IA : versions Mac officielles des deux modèles (programmes « universels », puces Apple M1, M2… et Mac Intel), empreintes vérifiées comme sous Windows ;
- détection de la puce : sur une puce Apple, la moitié de la mémoire est comptée comme mémoire graphique (elle est partagée) ;
- ligne de commande incluse dans l'application.

**Pour la construire sans Mac, avec Codemagic** (service en ligne qui prête un Mac ; 250 minutes gratuites par mois pour un compte personnel). Les réglages sont dans `codemagic.yaml` :

1. Créer un compte personnel sur [codemagic.io](https://codemagic.io) et connecter GitHub, en donnant accès à ce seul dépôt.
2. Ajouter l'application, puis lancer **« Start new build »** avec la branche `master` et le workflow « Vectorisateur pour Mac (puce Apple) ».
3. À la fin, télécharger les fichiers produits : le `.dmg` peut se trouver dans une archive `.zip`. Ils sont gardés 30 jours.

La construction se lance seulement à la main. Elle vérifie aussi que la ligne de commande trace une image sur Mac. Le `.dmg` obtenu est pour les Mac à puce Apple (M1 et suivants), pas pour les Mac Intel. Le code passe par les serveurs de Codemagic ; les images d'essai, hors suivi git, n'y vont pas.

**Pour la construire, sur un Mac** (macOS 10.15 ou plus récent) :

```sh
xcode-select --install        # outils d'Apple (une fois, environ 1 à 2 Go)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # Rust (une fois)
# Node.js : depuis nodejs.org (une fois)
npm install
npx tauri build
```

Le fichier à donner est `src-tauri/target/release/bundle/dmg/Vectorisateur_0.6.0_<puce>.dmg`. Il est fait pour le type de Mac où il est construit (puce Apple ou Intel).

**Pas de signature Apple.** La signature reconnue par Apple et la « notarisation » demandent un compte développeur payant (99 $ par an) : écarté, comme la signature payante sous Windows. L'application reçoit seulement une signature « locale ». À la première ouverture, macOS refusera de l'ouvrir ; il faut alors aller dans **Réglages Système → Confidentialité et sécurité**, puis cliquer sur **« Ouvrir quand même »** (une seule fois).

**Ligne de commande sur Mac** : elle se trouve dans l'application. Pour la taper par son nom dans le Terminal :

```sh
sudo ln -s /Applications/Vectorisateur.app/Contents/Resources/vectorisateur-cli /usr/local/bin/vectorisateur-cli
```

## Comment ça marche

1. **Préparation.** Un lissage qui respecte les bords (filtre bilatéral) efface le grain à l'intérieur des zones sans toucher aux contours. Puis une petite image est agrandie (jusqu'à environ 1 600 pixels de côté) puis très légèrement lissée. Ainsi le tracé ne suit plus l'escalier des pixels et les défauts du JPG s'effacent.
2. **Choix de la méthode.**
   - *Logo / aplats* : l'application retrouve les vraies couleurs du dessin en les mesurant comme l'œil les perçoit (espace de couleurs Lab), en ignorant les mélanges des bords. Chaque point prend ensuite la couleur franche la plus proche : pas de liseré gris, bords placés au demi-pixel.
   - *Illustration* :
     - **Traits à part** : les traits sombres et fins (contour des yeux, mèches) sont repérés, effacés de l'image des couleurs, puis tracés à part et posés par-dessus. Ils restent nets au lieu de se fondre dans les taches de couleur.
     - **Palette de 96 couleurs au plus** (64 à 128 selon le lissage), où les petites zones distinctes (bouche, nez) comptent davantage, pour qu'elles obtiennent leur propre couleur.
3. **Retrait du fond.** Sa couleur est lue sur les bords de l'image, puis il est effacé de proche en proche depuis ces bords. Le long du dessin, les points mélangés au fond sont retirés ou reprennent la vraie couleur du dessin : pas de liseré clair.
4. **Lissage des contours.** Une fois les couleurs fixées, chaque point prend la couleur la plus présente autour de lui : les petites bosses et les marches d'escalier le long des bords disparaissent (1, 2 ou 3 passes selon le niveau de lissage).
5. **Tracé** avec VTracer, puis remise à la taille de l'image d'origine.

Exemple mesuré sur un logo 3 couleurs de 736 × 736 pixels : 3 couleurs, 66 formes, 1,7 s (la référence Printoclock donne 3 couleurs et 76 formes).

## Limites connues (version 0.7)

| Point | Objectif | Mesuré aujourd'hui |
| --- | --- | --- |
| Poids de l'installateur | < 15 Mo | **2,5 Mo** ✔ (ligne de commande comprise ; module d'IA à part, à la demande) |
| Ouverture | < 2 s | 0,1 s ✔, mais ~27 s la toute première fois (antivirus) |
| Logo ~1 000 × 1 000 | aperçu < 1 s | **1,7 s** pour 736 × 736 ✘ (à accélérer) |
| Illustration 735 × 1 002 (lissage moyen) | — | 8,1 s, 9 866 formes, SVG de 6,6 Mo (0.6 : 3,8 s, 5 860 formes, 2,8 Mo, mais moins fidèle : 2,5 % de points nettement faux contre 1,3 %) |
| Taille des exports | taille d'origine, PNG jusqu'à × 4 | **exacte** (735 × 1 002 px → PNG de 2 940 × 4 008) ✔ |

- **IA mesurée sur un seul PC** (RTX 4060) : 1,3 à 3,8 s par image avec la carte graphique ; **23 s** pour le logo 736 × 736 sur le processeur seul (i7 8 cœurs). Sur un vrai PC modeste, le temps n'a pas été mesuré : sans carte graphique, compter probablement bien plus.
- **Version Mac** : construite avec Codemagic, pour puce Apple seulement. Les mesures de ce tableau viennent de Windows ; le module d'IA n'a pas encore été vérifié sur Mac.
- Ligne de commande : l'option `--ia` n'a pas été essayée depuis la ligne de commande (elle utilise le même code que la fenêtre, essayé, mais le module n'était pas installé sur l'ordinateur d'essai).
- Le choix automatique *aplats / illustration* n'a été réglé que sur deux images. Il sera vérifié sur la série d'essais de 20 images.
- **Fond** : seuls les fonds unis ou en dégradé régulier sont retirés. Un décor ou une photo reste. Un halo très doux qui se fond dans un fond blanc est coupé net : son bord clair se voit sur un tissu sombre.
- Les traits et la palette des illustrations ont été réglés sur **une seule image d'anime**, aux traits doux : à vérifier sur des images aux traits noirs francs (série d'essais).
- Avec le lissage *Fort*, la bouche de l'image d'essai est simplifiée en deux petits traits ; *Moyen* et *Faible* gardent sa forme.
- Pas encore d'aperçu sur t-shirt, d'alerte « détails trop fins », ni de version anglaise.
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

L'installateur est produit dans `src-tauri/target/release/bundle/nsis/`. La ligne de commande est construite d'abord (`beforeBuildCommand`), puis ajoutée à l'installateur avec ses réglages Windows (`tauri.windows.conf.json`, `windows/hooks.nsh` pour le « Path »). Pour Mac, voir « Version Mac » (`tauri.macos.conf.json`).

Pour essayer la ligne de commande sans installer : `cargo run --release --bin vectorisateur-cli -- --aide` dans `src-tauri`. La première construction prend environ 6 minutes, les suivantes 2 à 3 minutes.

### Banc d'essai (sans fenêtre)

Il trace une image avec plusieurs jeux de réglages et fabrique une planche de comparaison : vue entière et zone agrandie à 800 %. Il mesure aussi l'écart de couleur avec l'original (à lire avec `fond=garder`).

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
| `src-tauri/src/fond.rs` | Retrait du fond (avec ses essais automatiques : `cargo test --lib`) |
| `src-tauri/src/lignes.rs` | Calculs répartis sur les cœurs du processeur |
| `src-tauri/src/export.rs` | Exports SVG, PDF et PNG (agrandi ou non) |
| `src-tauri/src/ia.rs` | Module d'IA : téléchargement vérifié, détection du PC, profils, agrandissement |
| `src-tauri/src/lib.rs` | Commandes appelées par la fenêtre (tracer, enregistrer), tracé avec IA commun à la fenêtre et à la ligne de commande |
| `src-tauri/src/bin/cli.rs` | Ligne de commande `vectorisateur-cli` |
| `src-tauri/windows/hooks.nsh` | Installateur Windows : ajout et retrait du dossier dans le « Path » |
| `src-tauri/tauri.windows.conf.json`, `tauri.macos.conf.json` | Réglages propres à Windows (ligne de commande, « Path ») et à Mac (paquet .dmg, icône .icns, signature locale) |
| `src-tauri/examples/banc.rs` | Banc d'essai en ligne de commande |
| `src-tauri/examples/export.rs` | Essai des trois exports sur un SVG |
| `src-tauri/tauri.conf.json` | Fenêtre, installateur, icône |
| `codemagic.yaml` | Construction de la version Mac sur Codemagic (lancée à la main) |
| `icone/` | Propositions d'icône (A retenue) |
| `essais/` | Images d'essai et étalons : **hors suivi git** (images personnelles) |
| `livraison/` | Installateur à envoyer : hors suivi git |
| `LICENCES.md` | Licence de chaque brique (aucune GPL) |
| `CLAUDE.md` | Consignes et décisions du projet |

### Briques principales

Tauri 2 (fenêtre et installateur), VTracer 0.6.5 (tracé), image (lecture des images), tauri-plugin-dialog (fenêtre « Enregistrer sous »), resvg (export PNG), svg2pdf (export PDF), sha2 et windows (module d'IA). Toutes sous licence MIT ou Apache 2.0 : voir `LICENCES.md`.
