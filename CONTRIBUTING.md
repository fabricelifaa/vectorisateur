# Contribuer au Vectorisateur

Merci de vouloir aider. Le Vectorisateur est une petite application Windows, gratuite, qui transforme une image (logo, dessin, image d'anime) en dessin vectoriel pour l'impression de t-shirts en DTF (film à transférer). Ce fichier donne les règles à respecter avant de proposer un changement.

Pour installer les outils et construire l'application, voir la partie « Pour construire l'application » du [README](README.md).

## Les règles à ne jamais enfreindre

Une contribution qui casse l'une de ces règles sera refusée, même si elle améliore autre chose.

1. **Les images restent sur l'ordinateur.**
   - L'application n'envoie rien sur internet, ne mesure rien et ne demande aucun compte.
   - La seule connexion permise est le téléchargement du module d'IA, à la demande de l'utilisateur, depuis la page officielle du modèle, avec une empreinte SHA-256 vérifiée (`src-tauri/src/ia.rs`).
   - Pas de statistiques d'usage, pas de rapport d'erreur envoyé automatiquement, pas de vérification de mise à jour en ligne.
2. **Licences compatibles uniquement.**
   - Les briques (bibliothèques, programmes, modèles d'IA) doivent permettre de donner l'application sans publier son code : MIT, Apache 2.0, BSD, zlib, ISC ou équivalent.
   - Pas de GPL, ni de LGPL liée en statique, ni de licence « non commerciale ». C'est pour cette raison que Potrace a été écarté.
   - Toute nouvelle brique est ajoutée à [LICENCES.md](LICENCES.md) dans le même changement, avec un lien vers sa licence.
3. **Légèreté.**
   - L'installateur doit faire moins de 15 Mo (2,2 Mo aujourd'hui).
   - L'application doit s'ouvrir en moins de 2 secondes.
   - Avant d'ajouter une brique, mesure ce qu'elle ajoute à l'installateur et indique-le dans la description du changement.
   - Ce qui est lourd (modèles d'IA…) reste optionnel et se télécharge à la demande.
4. **Pas de signature payante, pas de service en ligne.** L'application doit pouvoir se construire et s'installer sans aucun compte ni abonnement.
5. **Ne rien promettre sur les photos.** Le Vectorisateur vise les logos, les dessins et les images d'anime. Les photos et les images très abîmées ne sont pas une cible de qualité.

## Les images d'essai

- **Ne mets jamais d'images personnelles dans le suivi git.**
  - Le dossier `essais/` (images d'essai, étalons, planches de comparaison) est exclu exprès, comme tous les fichiers `.jpg`, `.jpeg` et `.png` hors icônes.
  - Ce sont les images de quelqu'un : elles ne se partagent pas sans son accord.
- Pour montrer un problème ou une amélioration, décris l'image (type, taille, nombre de couleurs) ou utilise une image libre de droits dont tu donnes la source.

## Avant de proposer un changement de tracé

La qualité du tracé se juge à l'œil, agrandie. Pour tout changement dans `moteur.rs`, `couleurs.rs` ou `ia.rs` :

1. Passe le changement au **banc d'essai** (`src-tauri/examples/banc.rs`, voir le README) sur au moins **un logo en aplats** et **une image d'anime**.
2. Regarde le résultat **agrandi à 800 %** : bords, liserés entre deux couleurs, ronds, petits textes, visages.
3. Donne les chiffres avant et après, pour chaque image : nombre de formes, nombre de couleurs, temps de tracé, poids du SVG. Une baisse doit être dite telle quelle, pas arrondie.
4. Vérifie qu'il n'y a **pas de régression** sur l'autre type d'image. Une amélioration sur l'anime qui fait apparaître des liserés gris sur les logos n'est pas une amélioration.

Points à garder en tête pour le DTF (le procédé d'impression visé) :
- bords francs, sans halo ni liseré de couleur mélangée ;
- vrais trous : le tissu doit se voir à travers les zones vides ;
- les exports gardent la **taille d'origine** de l'image (PNG aux mêmes pixels, PDF à 96 ppp). C'est un choix de l'utilisatrice, ne le change pas sans en discuter.

## Avant de proposer un changement de la fenêtre

- La fenêtre est en HTML, CSS et JavaScript simples, **sans framework** (`ui/`). Garde-la ainsi.
- Vérifie la fenêtre à sa taille par défaut (1 200 × 760) **et** à sa taille minimale (900 × 560), avec une image chargée et la section « Agrandissement IA » ouverte. Rien ne doit disparaître ni être écrasé : un défaut de ce genre a déjà caché les boutons de lissage (corrigé en 0.4.2).
- Les textes s'adressent à quelqu'un qui ne programme pas : mots simples, pas de jargon. Si un terme technique est inévitable, explique-le.
- L'interface est en français.

## Écrire le code

- **Rust** : `cargo fmt` avant d'enregistrer ; `cargo build --release` sans erreur ni avertissement.
- **Noms et commentaires en français**, comme le reste du code (`tracer`, `Reglages`, `couleurs`…).
- Un commentaire explique **pourquoi**, surtout quand un choix vient d'un essai. Exemple dans `ia.rs` : l'IA reçoit une image sans transparence, parce que le modèle léger de Real-ESRGAN rendait sinon une image vide.
- Les réglages du tracé sont dans `Reglages` (`moteur.rs`). Un nouveau réglage y a une valeur par défaut, pour que le banc d'essai puisse le faire varier.

## Enregistrer et proposer

- Un enregistrement (commit) par changement qui fonctionne, avec un message en français qui dit ce qui change pour l'utilisateur.
  Exemple : « Version 0.4.2 : les boutons de lissage redeviennent visibles ».
- Si le changement modifie ce que voit ou fait l'utilisateur, mets à jour le [README](README.md). La partie « Limites connues » doit rester honnête.
- Une décision importante (format, préréglage par défaut, réglage retiré…) se note avec sa date dans la partie « Décisions » de [CLAUDE.md](CLAUDE.md).
- Le projet est suivi en local. Le code n'est publié sur aucun site (GitHub ou autre) sans l'accord de sa propriétaire : demande avant de pousser quoi que ce soit en ligne.

## Liste de vérification

Avant de proposer ton changement :

- [ ] Rien n'est envoyé sur internet (hors téléchargement volontaire du module d'IA).
- [ ] Toute nouvelle brique a une licence compatible et figure dans `LICENCES.md`.
- [ ] L'installateur fait toujours moins de 15 Mo ; poids avant / après indiqué.
- [ ] Aucune image personnelle n'est dans le suivi git.
- [ ] Tracé : banc d'essai passé sur un logo et une image d'anime, regardé à 800 %, chiffres avant / après donnés.
- [ ] Fenêtre : vérifiée à 1 200 × 760 et à 900 × 560, section IA ouverte.
- [ ] `cargo build --release` sans avertissement ; `npx tauri build` produit l'installateur.
- [ ] README et, si besoin, `CLAUDE.md` mis à jour.
