//! Calcul ligne par ligne, réparti sur les cœurs du processeur. Chaque ligne est
//! calculée à part : le résultat est le même quel que soit le nombre de cœurs.

/// Remplit `sortie` (des lignes de `largeur` valeurs) en appelant `f(y, ligne)`.
pub fn remplir<T: Send>(sortie: &mut [T], largeur: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    if sortie.is_empty() || largeur == 0 {
        return;
    }
    let hauteur = sortie.len().div_ceil(largeur);
    let fils = std::thread::available_parallelism().map_or(1, |n| n.get());
    let bloc = hauteur.div_ceil(fils).max(1);
    std::thread::scope(|s| {
        for (n, morceau) in sortie.chunks_mut(bloc * largeur).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (i, ligne) in morceau.chunks_mut(largeur).enumerate() {
                    f(n * bloc + i, ligne);
                }
            });
        }
    });
}
