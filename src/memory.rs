// Mémoire des photos d'entraînement, pour les revoir (révision).
//
// Avec une seule étape d'entraînement par photo, toujours dans le même ordre (pierre,
// feuille, ciseaux...), chaque photo tire le réseau vers le dernier geste vu, et il
// oublie les poses rencontrées au début. On garde donc les photos d'entraînement, et
// après chaque nouvelle photo, le réseau en revoit quelques-unes, tirées au hasard.
//
// À ÉCRIRE : add, pick (et leur utilisation dans main.rs).
// FOURNI : la structure, new, len, et le tirage au hasard (random).

use alloc::vec::Vec;

use crate::image::SmallImage;

pub struct Memory {
    /// Photos gardées, avec leur classe
    photos: Vec<(SmallImage, usize)>,
    /// Nombre maximum de photos gardées
    capacity: usize,
    /// État du générateur pseudo-aléatoire
    seed: u32,
}

impl Memory {
    /// Mémoire de `capacity` photos au plus (768 octets chacune) ; `seed` : point de départ
    /// du hasard (par exemple le compteur de cycles, DWT::cycle_count())
    pub fn new(capacity: usize, seed: u32) -> Self {
        Self { photos: Vec::with_capacity(capacity), capacity, seed }
    }

    /// Nombre de photos gardées
    pub fn len(&self) -> usize {
        self.photos.len()
    }

    /// Nombre au hasard entre 0 et n - 1 (générateur congruentiel linéaire). n > 0.
    fn random(&mut self, n: usize) -> usize {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as usize % n
    }

    /// Ajoute une photo et sa classe.
    ///
    /// À ÉCRIRE : tant que la mémoire n'est pas pleine, ajouter la photo à la fin. Quand
    /// elle est pleine, la photo remplace une photo tirée au hasard : on garde ainsi des
    /// photos de tout l'entraînement, pas seulement les dernières.
    pub fn add(&mut self, photo: SmallImage, class: usize) {
        let _ = (photo, class);
        todo!("Memory::add")
    }

    /// Une photo de la mémoire (et sa classe), tirée au hasard. La mémoire ne doit pas
    /// être vide.
    ///
    /// À ÉCRIRE.
    pub fn pick(&mut self) -> (SmallImage, usize) {
        todo!("Memory::pick")
    }
}
