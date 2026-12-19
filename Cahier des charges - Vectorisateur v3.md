# Vectorisateur

Cahier des charges, version 3 du 18 décembre 2026. Projet à part, sans lien avec VoodooEngine. Nouveau dans cette version : l’outil en ligne à égaler, et ce qu’il faut ajouter pour y arriver.

## 1. Le but

Une petite application Windows qui transforme une image en dessin vectoriel propre, net à n’importe quelle taille. Son premier usage est l’impression sur t-shirt : partir d’un logo ou d’un visuel trop petit ou flou, et obtenir un fichier net à la taille réelle du tirage. On dépose l’image, on compare, on exporte.

Trois exigences passent avant tout le reste :

- **La qualité du tracé :** des bords nets, des ronds bien ronds, pas de liseré entre deux couleurs.
- **La légèreté :** un installateur de moins de 15 Mo, une ouverture en moins de 2 secondes.
- **Le partage facile :** un seul fichier à envoyer à un ami, qui l’installe en double-cliquant, sans rien d’autre à télécharger dans la plupart des cas.

L’application se suffit à elle-même : aucun autre logiciel n’est nécessaire pour vectoriser, exporter ou regarder le résultat. Tout se passe sur l’ordinateur : aucune image n’est envoyée sur internet, il n’y a ni compte ni abonnement.

**La référence à égaler.** Ton ami veut un résultat aussi bon que celui du vectoriseur en ligne de Printoclock (printoclock.com/studio/functionality/vectoriser). C’est la barre fixée pour la qualité du tracé, sur les mêmes images. Ce que le Vectorisateur garde en plus : tout se fait sur l’ordinateur, sans envoyer l’image, sans compte, et à la taille réelle du tirage.

Est-ce atteignable ? Oui pour les logos, les textes et les dessins en aplats, y compris le style anime : ce sont les cas où un tracé soigné suffit. Pour les photos et les images très abîmées, ce n’est pas garanti (voir les risques). Je n’ai pas pu ouvrir la page de cet outil moi-même, le site refuse les visites automatiques : la liste exacte de ses réglages reste à relever (section 12).

## 2. Ce qu’on peut en attendre

| Type d’image | Résultat attendu |
| --- | --- |
| Logo, icône, symbole, texte | Excellent, souvent plus propre que l’original |
| Dessin en aplats, style anime, trait noir et blanc | Excellent à très bon |
| Illustration avec dégradés | Bon, en réglant le nombre de couleurs |
| Photo | Déconseillé : la photo perd son réalisme. Pour un t-shirt, mieux vaut imprimer la photo d’origine en grande taille. L’application le dit et laisse continuer. |

## 3. Le parcours

- On dépose une image (PNG, JPG, WEBP ou BMP), on la colle, ou on la choisit dans un dossier.
- L’application reconnaît le type d’image et propose le bon préréglage.
- Le résultat s’affiche à côté de l’original, avec une séparation que l’on fait glisser et un zoom commun aux deux.
- On ajuste si besoin. L’aperçu se met à jour tout seul.
- On indique la taille du tirage en centimètres, puis on exporte en PNG, en PDF ou en SVG.

## 4. Les fonctions de la version 1

### Préparation de l’image

C’est l’étape qui compte le plus pour la qualité.

- Nettoyage du bruit et des défauts du JPG.
- Agrandissement des petites images avant le tracé.
- Réduction des couleurs telle que l’œil les perçoit, en fusionnant les teintes presque identiques et les couleurs parasites des bords.
- Retrait du fond uni, en option. La transparence existante est respectée.

### Pour égaler la référence

Le moteur de tracé seul ne suffit pas pour atteindre le niveau des meilleurs outils en ligne. Quatre étapes s’ajoutent, écrites pour cette application :

- **Bords précis :** le bord d’une forme est lu dans le flou de l’image, au demi-pixel près, au lieu de suivre l’escalier des pixels.
- **Formes redressées :** une droite devient une vraie droite, un rond un vrai cercle, un angle reste net, et les courbes gardent peu de points.
- **Formes jointives :** deux couleurs voisines partagent exactement le même bord, sans trou ni liseré, même à très fort zoom.
- **Dégradés :** un dégradé simple reste un vrai dégradé au lieu de devenir des bandes de couleur. En option, car la sérigraphie et le flocage n’en veulent pas.

Pour les images très petites ou très floues, un module d’agrandissement fin est proposé en option. Il se télécharge une seule fois, à la demande : l’installateur reste léger.

### Réglages

- Préréglages : T-shirt (par défaut), Logo, Dessin, Noir et blanc, Illustration.
- Nombre de couleurs : automatique, ou de 2 à 64.
- Niveau de détail, coins plus ou moins arrondis, suppression des petites taches.
- Palette visible : cliquer sur une couleur permet de la changer ou de la rendre transparente.

### Impression sur t-shirt

- **Taille réelle :** largeur ou hauteur du visuel en centimètres, avec des raccourcis Poitrine (10 cm), Devant (28 cm) et Dos (32 cm), modifiables.
- **Aperçu sur t-shirt :** le visuel posé sur un t-shirt dont on choisit la couleur, pour repérer tout de suite un noir sur noir ou un fond blanc oublié.
- **Fond transparent et bords francs :** pas de halo clair ni de points à demi transparents autour du dessin.
- **Alerte détails trop fins :** les traits et petits éléments qui risquent de disparaître à la taille choisie sont signalés. Seuil de départ de 0,5 mm, réglable.
- **Peu de couleurs :** le nombre de couleurs reste affiché, car en sérigraphie ou en flocage chaque couleur est un passage de plus.

### Export

- **SVG :** formes groupées par couleur, lisible dans n’importe quel navigateur (Chrome, Edge, Firefox) et dans les logiciels de dessin vectoriel.
- **PDF :** de vrais tracés, à la taille réelle en centimètres.
- **PNG :** fond transparent, 300 points par pouce à la taille du tirage. Un visuel de 30 cm de large fait ainsi environ 3 543 pixels.
- **Une couleur par fichier,** en option, pour la sérigraphie et la découpe de flocage.

Les couleurs sont en RVB, comme à l’écran. L’imprimante ou son logiciel fait la conversion vers ses encres : un essai sur tissu reste nécessaire pour juger une teinte.

## 5. Ce qui n’est pas prévu

Pour rester légère, la version 1 ne fait pas : le dessin ou la retouche des points à la main, le traitement de plusieurs images à la fois, la version Mac ou téléphone, les mises à jour automatiques. Le traitement par lot est le premier candidat pour une version 2.

## 6. L’écran

Une seule fenêtre. L’image occupe le centre, les réglages tiennent dans une colonne étroite à droite, et le bouton d’export reste toujours visible. Les réglages fins sont repliés par défaut.

L’interface est en français, avec l’anglais en option pour un ami qui ne lit pas le français. Elle suit le thème clair ou sombre de Windows et reste utilisable sur un écran de 1280 × 720.

## 7. Choix technique

Je recommande **Tauri**, un outil qui fabrique de petites applications Windows. Il utilise le moteur d’affichage déjà présent dans Windows (WebView2) au lieu d’embarquer un navigateur entier. Le moteur de tracé VTracer est écrit dans le même langage, le Rust, donc tout tient dans un seul programme.

VTracer sert de base. Les étapes « bords précis », « formes redressées » et « formes jointives » de la section 4 sont ajoutées par-dessus, dans le même programme.

| Solution | Poids de l’installateur | Avis |
| --- | --- | --- |
| Tauri (retenue) | Environ 5 à 15 Mo | Léger, rapide, installateur intégré |
| Electron | Environ 80 à 120 Mo | Embarque tout un navigateur, trop lourd ici |
| Python empaqueté | Environ 60 à 150 Mo | Lent à ouvrir, souvent signalé à tort par les antivirus |

Les poids sont des ordres de grandeur, à mesurer dès l’étape 1.

### Les briques et leurs licences

Uniquement des licences qui permettent de donner ou de vendre l’application. Potrace, très connu, est écarté : sa licence GPL obligerait à publier tout le code.

| Brique | Rôle | Licence |
| --- | --- | --- |
| VTracer 0.6 | Tracé des formes | MIT ou Apache 2.0 |
| svg2pdf | Export PDF | MIT ou Apache 2.0 |
| resvg | Export PNG et contrôle | Permissive, à confirmer à l’étape 1 |
| Tauri 2 | Fenêtre et installateur | MIT ou Apache 2.0, à confirmer à l’étape 1 |

## 8. L’installateur

- Un seul fichier, par exemple Vectorisateur-1.0-setup.exe.
- Windows 10 et 11, en 64 bits. Pas besoin des droits d’administrateur.
- Raccourci dans le menu Démarrer, raccourci sur le bureau en option, désinstallation propre.
- Si WebView2 manque, l’installateur le télécharge : il faut alors internet une fois. Il est déjà présent sur la plupart des ordinateurs à jour. Une version entièrement hors ligne est possible, mais elle pèse environ 127 Mo de plus.

**Le message de Windows.** Sans signature payante, Windows affichera sans doute « Windows a protégé votre ordinateur ». L’ami devra cliquer sur « Informations complémentaires », puis « Exécuter quand même ». Sur certains Windows 11 où le Contrôle intelligent des applications est actif, l’installation peut être bloquée. Même signée, une application nouvelle peut montrer cet avertissement au début. Pour un envoi entre amis, je conseille de ne pas payer de signature ; on la reverra en cas de diffusion publique.

## 9. Critères de réussite

| Point contrôlé | Objectif |
| --- | --- |
| Poids de l’installateur | Moins de 15 Mo |
| Ouverture | Moins de 2 secondes |
| Logo de 1000 × 1000 pixels | Aperçu en moins de 1 seconde |
| Illustration de 4000 × 4000 pixels | Moins de 10 secondes, sans blocage de la fenêtre |
| Mémoire utilisée | Moins de 500 Mo sur un usage courant |
| Liserés et trous entre les formes | Aucun visible à un zoom de 800 % |
| Taille du PDF et du PNG exportés | Égale à la taille demandée, à 1 mm près |
| Comparaison avec l’outil de référence | Résultat jugé au moins aussi bon par ton ami sur 9 images sur 10 de la série, à l’écran à 800 % et imprimé |
| Essai sur un vrai t-shirt | Bords nets, sans halo, jugés bons par ton ami |
| SVG ouvert dans un navigateur | Formes correctes, bonnes couleurs, sans réparation |
| Installation chez un ami | Réussie sur un ordinateur où rien n’a été préparé |

Temps à mesurer sur ton ordinateur, puis sur une machine plus modeste.

Les essais portent sur une série fixe d’une vingtaine d’images : logos flous reçus par téléphone, visuels de t-shirt, symboles, traits fins, petits textes, dégradés, transparence, JPG abîmés, très petites et très grandes images, et des images d’anime générées (au moins cinq, car c’est un de ses usages courants).

Chaque image de la série passe aussi dans l’outil de référence. Les deux résultats sont comparés côte à côte, au même zoom, sans dire lequel est lequel à la personne qui juge.

## 10. Les étapes

|  | Étape | Fini quand… |
| --- | --- | --- |
| 1 | Squelette : fenêtre, tracé simple, installateur | Le setup s’installe et pèse moins de 15 Mo |
| 2 | Qualité : préparation de l’image, couleurs, préréglages | La série d’essais te convient à l’œil et tient la comparaison avec la référence |
| 3 | Écran : comparaison, zoom, palette, réglages | Tu t’en sers sans explication |
| 4 | Exports à la taille réelle et aperçu sur t-shirt | Le SVG et le PDF s’ouvrent dans un navigateur, le PNG dans Photos, à la bonne taille |
| 5 | Finition : icône, anglais, essai chez l’ami | L’ami l’installe seul et imprime un t-shirt avec |

L’installateur vient dès l’étape 1 : si le poids ou l’envoi pose problème, on le sait tout de suite.

## 11. Risques

- **Antivirus :** un programme récent et non signé peut être signalé à tort. On teste l’installateur avec Windows Defender et Avast avant l’envoi.
- **Images trop complexes :** au-delà d’un certain nombre de formes, l’application prévient et propose de simplifier.
- **VTracer :** une version 1.0 est en préparation. On part sur la version stable 0.6 et on ne change qu’après comparaison.
- **Outil de référence :** son fonctionnement n’est pas connu. S’il s’appuie sur un modèle d’IA entraîné sur beaucoup d’images, l’égaler sur les photos et les images très abîmées n’est pas garanti. On le saura dès l’étape 2, avec la comparaison sur la série d’essais.

## 12. À décider ou à fournir avant de commencer

- L’icône. Le nom est décidé : Vectorisateur.
- Quelle technique ton ami utilise-t-il : film à transférer (DTF), impression directe sur tissu (DTG), sérigraphie, flocage découpé, sublimation ? Cela décide du format à soigner en premier.
- Genre de visuels, réponse de ton ami : « Dessin et logo la plupart du temps. Je prends souvent des images pour les t-shirts ou je génère des images d’anime et je vectorise pour contrôler la qualité. » Ce sont les cas où le Vectorisateur peut égaler la référence. Les images d’anime générées ont souvent des ombres douces : le réglage du nombre de couleurs et l’option des dégradés sont là pour elles.
- Système, réponse reçue : Windows 10. Reste à savoir s’il lit le français.
- Prix, réponse reçue : gratuite, pas à vendre. Donc pas de signature payante.
- Deux ou trois images passées dans l’outil de référence : l’image de départ, le fichier obtenu, et une capture d’écran de ses réglages. Elles servent d’étalon et disent quels réglages il offre.
