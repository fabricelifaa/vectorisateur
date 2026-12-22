# Vectorisateur : consignes pour Claude

Tu arrives sur un projet qui n'a pas encore de code. Ce dossier contient le cahier des charges et ces consignes. Ton travail : construire l'application avec la personne qui t'ouvre ce dossier, étape par étape.

## Le projet en trois phrases

Le Vectorisateur est une application Windows qui transforme une image (logo, dessin, image d'anime générée) en dessin vectoriel net à n'importe quelle taille, pour l'impression sur t-shirt. Tout se passe sur l'ordinateur : aucune image envoyée sur internet, pas de compte, application gratuite. La barre de qualité est le vectoriseur en ligne de Printoclock : le résultat doit être au moins aussi bon sur les mêmes images.

## Commence par lire le cahier des charges

- `Cahier des charges - Vectorisateur v3.md` : la version à suivre, en texte.
- `Cahier des charges - Vectorisateur v3.docx` : le même, mis en page pour Word.
- `Cahier des charges - Vectoriseur.docx`, s'il est là : ancienne version, dépassée. Ne t'en sers pas.

Le cahier a été écrit pour la personne qui a commandé l'étude au nom de son ami, à une époque où c'est elle qui devait faire construire l'application. Ce n'est plus le cas, donc lis-le ainsi :

- « ton ami » = **la personne avec qui tu travailles maintenant**. C'est elle qui imprime des t-shirts et qui se servira de l'application.
- « tu », « ton ordinateur », « te convient » = elle aussi, désormais : c'est elle qui juge les résultats, et les temps se mesurent sur son ordinateur.
- « Installation chez un ami » = une installation avec le seul installateur, sur un ordinateur où rien n'a été préparé (un autre ordinateur que celui où tu construis, si elle en a un sous la main).

Le dossier s'appelle encore « Vectoriseur » ; le nom de l'application est **Vectorisateur**.

## La personne avec qui tu travailles

- Elle imprime des t-shirts. Ses mots : « Dessin et logo la plupart du temps. Je prends souvent des images pour les t-shirts ou je génère des images d'anime et je vectorise pour contrôler la qualité. »
- Son ordinateur est sous Windows 10.
- Rien ne dit qu'elle programme. Pars du principe que non : c'est toi qui construis, elle qui essaie et qui juge. Parle-lui avec des mots simples, sans jargon, et explique un terme technique la première fois que tu t'en sers.
- Parle-lui dans la langue de son premier message.
- Ce qu'on ne sait pas encore sur elle est dans la liste ci-dessous. Ne le devine pas : demande.

## À demander avant d'écrire du code

1. Sa technique d'impression : film à transférer (DTF), impression directe sur tissu (DTG), sérigraphie, flocage découpé, sublimation ? Cela décide du format d'export à soigner en premier.
2. Deux ou trois images qu'elle a passées dans l'outil de Printoclock : l'image de départ, le fichier obtenu, et une capture d'écran des réglages de l'outil. Ce sont les étalons de qualité.
3. Une vingtaine d'images de son travail réel pour la série d'essais (section 9 du cahier), dont au moins cinq images d'anime générées.
4. L'icône : en a-t-elle une, ou faut-il en proposer ?
5. La place libre sur son disque et l'âge de son ordinateur (voir « Préparer l'ordinateur »).

Tu peux monter le squelette de l'étape 1 pendant qu'elle rassemble les images, mais n'attaque pas l'étape 2 (la qualité) sans les étalons du point 2.

## Comment avancer

- Suis les cinq étapes de la section 10 du cahier, dans l'ordre. Une étape est finie quand son critère « Fini quand… » est rempli **et** qu'elle l'a essayé elle-même.
- L'installateur vient dès l'étape 1 : s'il est trop lourd ou bloqué par Windows, il faut le savoir tout de suite.
- À la fin de chaque étape, donne-lui quelque chose à essayer et dis-lui en deux lignes quoi regarder.
- Pour la qualité du tracé (étape 2), travaille d'abord sans la fenêtre : un petit programme en ligne de commande qui passe toute la série d'essais et fabrique des images de comparaison côte à côte. Tu peux ainsi regarder toi-même les résultats et corriger avant de lui montrer.
- Avant de dire qu'un tracé est bon, regarde-le agrandi à 800 % : bords, liserés entre deux couleurs, ronds, petits textes.
- La comparaison avec l'outil de référence se fait comme le cahier le décrit : mêmes images, même zoom, sans lui dire quel résultat vient d'où.
- Dis toujours ce qui a été essayé et ce qui ne l'a pas été. Si une cible du cahier n'est pas atteinte (poids, vitesse, qualité sur un type d'image), dis-le avec les chiffres au lieu de l'arrondir.
- Si un choix du cahier se révèle mauvais à l'usage, explique pourquoi et propose autre chose avant de changer. Le cahier fixe le but, pas chaque détail.

## Préparer l'ordinateur

Le choix technique du cahier (Tauri 2, langage Rust, moteur de tracé VTracer) demande des outils de construction sur son ordinateur. Ils sont gros (plusieurs gigaoctets au total) et longs à installer.

- Vérifie dans la documentation actuelle de Tauri la liste exacte de ce qu'il faut pour Windows ; ne te fie pas à ta mémoire, les versions changent.
- Avant d'installer quoi que ce soit, dis-lui ce que c'est, combien ça pèse, et attends son accord.
- La première construction peut durer de longues minutes et faire chauffer un ordinateur modeste. Préviens-la.
- Ces outils servent à fabriquer l'application. Les amis à qui elle l'enverra n'auront besoin que de l'installateur.

## Règles à ne pas enfreindre

- **Ses images restent sur son ordinateur.** L'application n'envoie rien sur internet, ne mesure rien, ne demande aucun compte. Toi non plus : n'envoie aucune de ses images à un service en ligne sans qu'elle le demande.
- **Licences** : uniquement des briques dont la licence permet de donner l'application sans publier son code (MIT, Apache 2.0 ou équivalent). Potrace est écarté pour cette raison (GPL). Vérifie la licence de chaque brique dans son dépôt à l'étape 1, y compris celles marquées « à confirmer » dans le cahier, et tiens la liste à jour dans un fichier `LICENCES.md`.
- **Le site de Printoclock refuse les visites automatiques.** N'insiste pas et ne cherche pas à contourner. Pour savoir ce que fait l'outil, demande-lui des captures d'écran et des fichiers obtenus.
- **Légèreté** : installateur de moins de 15 Mo, ouverture en moins de 2 secondes. Avant d'ajouter une brique, regarde ce qu'elle pèse. Le module d'agrandissement fin reste en option et se télécharge à la demande.
- **Pas de signature payante**, pas de mise en ligne, pas d'envoi du code vers un site (GitHub ou autre) sans sa demande.
- **Les photos** : le cahier ne promet pas d'égaler la référence sur les photos et les images très abîmées. Ne le promets pas non plus.

## Ranger le travail

- Mets le code dans ce dossier, sous suivi git local (`git init`), avec un enregistrement à chaque point qui marche.
- Garde la série d'essais et les étalons dans un dossier à part, hors du suivi git : ce sont ses images.
- Quand une décision est prise avec elle (technique d'impression, préréglage par défaut, un réglage retiré…), note-la à la fin de ce fichier, sous « Décisions », avec la date. La séance suivante repartira de là.

## Décisions

- Nom : Vectorisateur. Système : Windows 10 et 11. Application gratuite, pas à vendre.
- Le code s'écrit sur l'ordinateur de la personne qui imprime, avec son propre compte Claude.
- 2026-12-19 : technique d'impression = **DTF** (film à transférer). Priorité : PNG transparent 300 ppp à la taille réelle, bords francs sans halo, vrais trous (le tissu doit se voir à travers), dégradés autorisés.
- 2026-12-19 : premier étalon Printoclock = `essais/etalons/file-2.jpeg` → `file-2.pdf` (3 couleurs, fond gris opaque, blancs peints en gris par-dessus le noir, 19,5 cm = taille en pixels). La capture d'écran des réglages de l'outil manque encore.
- 2026-12-19 : série d'essais de 20 images fournie plus tard. Icône : à proposer par Claude. Disque : environ 200 Go libres.
- 2026-12-19 : Rust 1.100.1 (stable-msvc) installé avec rustup. Outils C++ déjà présents via Visual Studio Community 2026 **Insiders** (préversion, 18.12, MSVC 14.44 et 14.52, Windows SDK 10.0.26100) : `vswhere` ne le voit qu'avec `-prerelease`. Un programme Rust de test se construit et tourne. WebView2 déjà présent. Pas de winget.
- 2026-12-19 : icône choisie = **A · La courbe** (`icone/A-courbe.svg`), version finale à l'étape 5.
- 2026-12-19 : étape 1 construite (en attente de son essai). VTracer **0.6.5** retenu (la 1.0.0 est sortie : à comparer à l'étape 2). Tauri 2.13.1, fenêtre en HTML/CSS/JS sans framework. Installateur NSIS, installation pour l'utilisateur seul, **1,61 Mo**. Ouverture : 0,1 s, mais 27 s à la toute première ouverture (probablement l'analyse antivirus d'un programme nouveau). Tracé brut de file-2 : 580 formes en 0,85 s, beaucoup de gris parasites et de petits trous entre formes en mode Cutout : c'est le chantier de l'étape 2. Installateur copié dans `livraison/` (hors git). Banc d'essai : `cargo run --release --example banc -- sortie images...` dans `src-tauri`.
- 2026-12-19 : icône A ajoutée à l'installateur (`installerIcon`, 1,61 Mo). Signature : pas de signature gratuite qui enlève l'avertissement sans mise en ligne du code (SignPath Foundation = code public + construction automatique sur GitHub ; certificat « fait maison » inutile chez les amis ; Artifact Signing de Microsoft = payant). Décision en attente de sa réponse.
- 2026-12-19 : retour de son essai (`essais/etalons/avant.jpeg` → `Apres.jpeg`) : tracé « pixelisé », détails perdus. Corrigé en version 0.2 : agrandissement jusqu'à ~1600 px (Catmull-Rom) + léger flou, puis deux modes choisis automatiquement. **Aplats** : palette Lab prise dans les zones unies seulement, couleurs de bord retirées, chaque point ramené à la couleur la plus proche (file-2 : 3 couleurs, 66 formes, 1,7 s, plus de liseré à 800 %). **Illustration** : VTracer sur image agrandie, précision 7, écart 14 (avant.jpeg : 10 025 formes, 5,5 s, 4,4 Mo). Seuil auto : couverture palette (tolérance ΔE 4) ≥ 0,95 et ≤ 8 couleurs ; réglé sur 2 images seulement (logo 0,994, anime 0,837). Essayé et écarté pour l'illustration : palette commune (perd lèvres et nuances de peau).
- 2026-12-19 : ajoutés à sa demande : bouton « ↺ Nouvelle image » (vide tout), enregistrement par la fenêtre « Enregistrer sous » (tauri-plugin-dialog) avec notification qui donne le chemin. README écrit à sa demande. Installateur 0.2 : 1,7 Mo. Première ouverture d'un nouveau programme ~27 s (antivirus probable), puis 0,1 s.
- 2026-12-19 : version 0.3, à sa demande (« un peu plus lisser ») : filtre bilatéral (lissage qui respecte les bords) avant agrandissement + réglage **Lissage Faible / Moyen (défaut) / Fort** dans la fenêtre. Moyen sur avant.jpeg : 7 460 formes, 4,2 s (au lieu de 10 025). Un premier « Fort » trop agressif (perdait la bouche) a été adouci. Export **SVG / PNG 300 ppp / PDF** à la largeur du tirage en cm (raccourcis 10 / 28 / 32), tailles vérifiées exactes (28,00 cm). Briques ajoutées : resvg 0.45, svg2pdf 0.13, png 0.18 (licences OK). Installateur 2,1 Mo.
- 2026-12-19 : son ordinateur : NVIDIA RTX 4060, i7-10700KF, 32 Go. Question IA locale posée : réponse donnée (IA d'agrandissement avant tracé, en module optionnel), en attente de sa décision.
- 2026-12-19 : **à sa demande, plus de largeur de tirage** : les exports SVG / PNG / PDF gardent la taille de l'image d'origine (PNG = mêmes pixels ; PDF à 96 ppp, comme Printoclock). Raccourcis Poitrine / Devant / Dos retirés. Écart assumé avec le cahier (§4 « Taille réelle »), décidé par elle.
- 2026-12-19 : icône A ajoutée aussi au désinstallateur (`uninstallerIcon`).
- 2026-12-19 : version 0.4 : module d'IA optionnel téléchargé à la demande, **Real-CUGAN** (nihui realcugan-ncnn-vulkan 20220728, MIT ; modèles bilibili MIT) et **Real-ESRGAN** (realesrgan-ncnn-vulkan v0.2.5.0, MIT ; modèles BSD-3), empreintes SHA-256 figées dans `src/ia.rs`. Choix ncnn-vulkan plutôt qu'ONNX Runtime : versions officielles prêtes, toutes cartes (Vulkan), tuiles. Profils puissant / moyen / modeste (détection DXGI + mémoire) + case « mode économe ». **Non testé de bout en bout** : l'exécution des programmes téléchargés a été refusée par le contrôle automatique de la session ; à tester avec elle.
- 2026-12-19 : IA testée (autorisée par elle). Sur RTX 4060 : 1,3 à 3,8 s par image ; Real-CUGAN sur processeur seul 18 à 23 s (logo 736², anime 735×1002) ; Real-ESRGAN refuse le processeur (« invalid gpu device ») → l'application le dit et propose Real-CUGAN. **Défaut trouvé et corrigé** : avec une entrée RVBA, Real-ESRGAN léger rendait une image transparente (tracé vide) → l'IA reçoit maintenant du RVB. Profil Modeste : 1 200 px avec puce graphique, 800 px et tuiles 192 sur processeur. À 800 % : contours plus nets avec IA sur les deux images ; ESRGAN complet = visage le plus propre ; ESRGAN blanchit le fond gris du logo. Version 0.4.1.
- 2026-12-19 : version 0.4.2 : les boutons Lissage Faible / Moyen / Fort étaient écrasés à 0 px (invisibles) dans la colonne de droite depuis l'ajout de la section IA (0.4) ; corrigé (les éléments de la colonne ne se compriment plus, la colonne défile). Les niveaux n'avaient jamais été retirés du code.
- 2026-12-19 : version 0.5, à sa demande (pistes 1 et 3, puis choix des couleurs). **Pastilles de couleur** (choisies par elle plutôt que des boutons numérotés) : un clic retire une couleur, ses zones prennent la couleur restante la plus proche ; changer de lissage ou d'IA remet toutes les couleurs. Illustrations désormais réduites à une palette de 48 couleurs au plus (exposant 0,3 : les petites zones comptent davantage ; fusion ΔE 3 ; tous les points échantillonnés), au lieu des nuances libres de VTracer. **Traits** (piste 1) : fermeture sur la clarté, largeur 2 px, contraste 25, traits effacés puis tracés par-dessus avec leurs propres couleurs ; un trait de couleur unique a été essayé et écarté (bandes grises). **Contours** (piste 3) : filtre majoritaire sur la palette, 1/2/3 passes selon Faible/Moyen/Fort. Anime moyen : 5 860 formes, 3,8 s, 2,8 Mo (0.4.1 : 7 460, 4,2 s, 3,2 Mo) ; bouche réduite à deux traits en Moyen, mieux gardée en Faible. Logo : quasi inchangé (65 formes). **Défaut corrigé** : palette différente à chaque lancement (ordre d'une table de hachage) → triée. Réglé sur une seule image d'anime aux traits doux : à vérifier sur la série d'essais. Retirer le fond = le remplacer par la couleur la plus proche (pas de transparence) : à traiter avec le retrait du fond. Mémoire de l'agrandissement IA ajoutée (pas relancée à chaque clic). Logo ajouté en tête du README.
- 2026-12-19 : version 0.6, à sa demande : **ligne de commande** \`vectorisateur-cli\` (options en français : --format svg,png,pdf ; --sortie ; --lissage ; --retirer ; --couleurs ; --ia ; --econome ; --installer-ia ; dossiers et jokers * ? développés par le programme, car le terminal Windows ne le fait pas). Installée à côté de l'application ; dossier ajouté au « Path » de l'utilisateur par un crochet NSIS (PowerShell, registre lu sans développer les %VARIABLES%, type ExpandString gardé), retiré à la désinstallation : **essayé** (installation silencieuse, commande trouvée par son nom, désinstallation = Path identique à la copie d'avant, puis réinstallation). Installateur 2,5 Mo. **Version Mac préparée mais ni construite ni essayée** (il faut un Mac) : défaut trouvé et corrigé, vtracer et image étaient déclarés « Windows seulement » dans Cargo.toml ; IA Mac = archives officielles macOS (universelles, MoltenVK), empreintes relevées ; puce Apple = moitié de la mémoire comptée comme graphique ; .dmg avec signature locale seulement (notarisation Apple payante, écartée). Construction possible avec un Mac, ou avec un service en ligne (GitHub) : pas sans son accord (code mis en ligne).
- 2026-12-22 : à sa demande, les trois fichiers du cahier des charges sont hors suivi git (`.gitignore`) mais restent dans le dossier ; le README ne les cite plus et précise que l'application Windows est sans certificat.
- 2026-12-22 : à sa demande, construction Mac par **Codemagic** : `codemagic.yaml` écrit (Mac M2, compte personnel : 250 min gratuites par mois, lancement manuel, puce Apple seulement, vérifie la ligne de commande sur Mac). **Pas encore lancé** : elle doit créer son compte et démarrer la construction. **Défaut trouvé et corrigé** : sur une machine vierge, la construction échouait (Windows et Mac) car Tauri exige `vectorisateur-cli` avant qu'il soit construit → `build.rs` pose un fichier provisoire. Vérifié sous Windows par une construction complète depuis une copie neuve.
- 2026-12-22 : version Mac 0.6.0 construite et publiée par elle sur la page des versions GitHub (`Vectorisateur_0.6.0_aarch64.dmg`, puce Apple), à côté de l'installateur Windows ; README mis à jour à sa demande. Dépôt renommé `fabricelifaa/vectorisateur`. IA sur Mac : pas encore vérifiée.
- 2026-12-22 : version 0.7, à sa demande. **On laisse de côté DTF et 300 ppp** ; but : sorties de bonne qualité, fidèles à l'image envoyée. **PNG agrandi** ×4 par défaut (×2, ×1 au choix ; 8 000 px au plus), redessiné depuis le tracé. **Fond toujours retiré par défaut** (`fond.rs` : couleur lue sur les bords, unie ou dégradé linéaire, effacement depuis les bords, points mélangés recolorés = pas de liseré ; logos : sur l'image déjà réduite à sa palette) ; choix « Retiré / Retiré, trous compris / Gardé ». Fond en décor ou photo : gardé, avec un message (il faudrait une IA de détourage, pas proposée). **Fidélité** des illustrations : agrandies jusqu'à 3 200 px, 96 couleurs (128 Faible, 64 Fort), chaque couleur = moyenne réelle de ses points. Mesuré sur avant.jpeg, fond gardé : points faux (ΔE > 10) 2,5 % → 1,3 %, écart moyen 3,45 → 2,05 ; bouche et nez gardés en Moyen. Prix : 8,1 s au lieu de 3,8 et SVG 6,6 Mo au lieu de 2,8 (VTracer = deux tiers du temps, sur un seul cœur). Calculs lourds répartis sur les cœurs (`lignes.rs`). Logo : 1,7 s. Installateur 2,5 Mo. Limites vues : halo très doux coupé net, petits éclats isolés gardés. Réglé sur 2 images ; IA avec 0.7 pas essayée ; pas essayé dans la vraie fenêtre (interface vérifiée avec de fausses données).
