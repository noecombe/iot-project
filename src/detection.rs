// Image du fond et différence avec le fond.
//
// Le fond (la scène sans main) est mémorisé au démarrage et à chaque changement de
// mode. Il sert à vérifier qu'une photo contient bien une main avant de l'utiliser :
// une photo vide apprendrait n'importe quoi au réseau.
//
// La caméra règle son exposition toute seule : toute l'image peut devenir plus claire
// ou plus sombre d'un coup. Ce n'est pas une main : avant de comparer deux images, on
// retire à chacune sa luminosité moyenne, pour ne comparer que les formes.
//
// À ÉCRIRE : mean, mean_abs_diff, average, la fin de learn_background, la valeur de PRESENT.
// FOURNI : l'attente de la stabilisation de l'exposition, dans learn_background.

use defmt::println;

use crate::image::{self, SMALL_HEIGHT, SMALL_WIDTH, SmallImage};
use crate::utils::{Camera, Delay, Leds};

/// Photos moyennées pour mémoriser le fond
const BACKGROUND_FRAMES: usize = 4;
/// Photos stables de suite avant de mémoriser le fond (exposition automatique réglée)
const SETTLE_FRAMES: u32 = 3;
/// Au plus ce nombre de photos d'attente (~0,4 s par photo)
const MAX_SETTLE_FRAMES: u32 = 30;

/// Écart au fond (niveaux de gris, de 0 à 255) au-dessus duquel une main est présente.
/// À MESURER : afficher l'écart au fond (mean_abs_diff) pour des photos sans main, puis
/// avec une main, et choisir un seuil entre les deux, avec de la marge.
pub const PRESENT: u32 = 0;
/// Mouvement entre deux photos (niveaux de gris) en dessous duquel l'image est stable
pub const STILL: u32 = 6;

/// Luminosité moyenne d'une image (0 à 255).
///
/// À ÉCRIRE : somme des 768 pixels (en u32 : 768 x 255 ne tient pas dans un u8), divisée
/// par leur nombre. Renvoie un i32, pratique pour les différences.
pub fn mean(image: &SmallImage) -> i32 {
    let _ = image;
    todo!("mean : luminosité moyenne")
}

/// Moyenne des différences absolues entre deux images (0 à 255), après avoir retiré à
/// chacune sa luminosité moyenne : un changement d'exposition de toute l'image ne compte pas.
///
/// À ÉCRIRE : pour chaque pixel, |(a - moyenne de a) - (b - moyenne de b)|, en i32
/// (`unsigned_abs()` donne la valeur absolue en u32) ; puis la moyenne sur les 768 pixels.
/// Astuce : `a.iter().flatten().zip(b.iter().flatten())` parcourt les pixels des deux
/// images ensemble.
pub fn mean_abs_diff(a: &SmallImage, b: &SmallImage) -> u32 {
    let _ = (a, b);
    todo!("mean_abs_diff : différence moyenne entre deux images")
}

/// Mémorise le fond : moyenne de quelques photos sans main (LED jaune pendant ce temps).
pub fn learn_background(camera: &mut Camera, delay: &mut Delay, leds: &mut Leds) -> SmallImage {
    println!("Fond : ne rien mettre devant la camera...");
    leds.off();
    leds.yellow.set_high();

    // FOURNI. Attendre que l'exposition automatique de la caméra soit stable : juste
    // après la configuration, ou quand la scène change, la caméra règle sa luminosité
    // pendant quelques photos (mesuré : 5 à 10 photos). Un fond mémorisé trop tôt ne
    // correspondrait plus à la scène, et toutes les photos sembleraient contenir une main.
    let mut previous = image::capture(camera, delay);
    let mut stable = 0;
    let mut frames = 1;
    while stable < SETTLE_FRAMES && frames < MAX_SETTLE_FRAMES {
        let im = image::capture(camera, delay);
        let motion = mean_abs_diff(&im, &previous);
        let shift = (mean(&im) - mean(&previous)).unsigned_abs();
        stable = if motion < STILL && shift <= 2 { stable + 1 } else { 0 };
        previous = im;
        frames += 1;
    }
    if stable < SETTLE_FRAMES {
        println!("Exposition pas stable apres {} photos (quelque chose bouge ?)", frames);
    }

    // À ÉCRIRE : prendre BACKGROUND_FRAMES photos, puis renvoyer leur moyenne (`average`),
    // moins bruitée qu'une seule photo. Éteindre la LED jaune et afficher « Fond memorise ».
    todo!("learn_background : moyenne de BACKGROUND_FRAMES photos")
}

/// Moyenne de plusieurs images, pixel par pixel.
///
/// À ÉCRIRE : pour chaque position (y, x), la somme des pixels de toutes les images (en
/// u32), divisée par le nombre d'images.
pub fn average(images: &[SmallImage]) -> SmallImage {
    let _ = images;
    todo!("average : moyenne de plusieurs images")
}
