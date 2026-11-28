// Image de la caméra : lecture en flux, niveaux de gris, réduction, affichage.
//
// La caméra est configurée en QVGA : 320 x 240 pixels, RGB565 (2 octets par pixel,
// octet de poids fort en premier), soit 153 600 octets. L'image ne tient pas en
// mémoire à côté du tas de Burn (480 Ko sur les 512 Ko de RAM) : on la lit rangée par
// rangée (640 octets) dans la mémoire (FIFO) de la caméra, et on la réduit au fur et à
// mesure en une petite image en niveaux de gris de 32 x 24 (moyenne de blocs de 10 x 10
// pixels). C'est cette petite image que verra le réseau.
//
// À ÉCRIRE : gray, read_small, capture, normalize.
// FOURNI (outils d'affichage) : print_ascii, dump_small, dump_rgb565.

use defmt::println;
use stm32h7xx_hal::hal::blocking::delay::DelayMs;

use crate::utils::Camera;

/// Largeur de l'image de la caméra (pixels)
pub const WIDTH: usize = 320;
/// Hauteur de l'image de la caméra (pixels)
pub const HEIGHT: usize = 240;
/// Octets par rangée de pixels (RGB565 : 2 octets par pixel)
pub const ROW_BYTES: usize = WIDTH * 2;
/// Octets d'une image
pub const FRAME_BYTES: usize = ROW_BYTES * HEIGHT;

/// Côté des blocs moyennés (pixels)
pub const BLOCK: usize = 10;
/// Largeur de la petite image
pub const SMALL_WIDTH: usize = WIDTH / BLOCK;
/// Hauteur de la petite image
pub const SMALL_HEIGHT: usize = HEIGHT / BLOCK;

/// Petite image en niveaux de gris (0 = noir, 255 = blanc), rangée par rangée :
/// image[y][x], y de 0 à 23 (de haut en bas), x de 0 à 31 (de gauche à droite)
pub type SmallImage = [[u8; SMALL_WIDTH]; SMALL_HEIGHT];

/// Niveau de gris (0 à 255) d'un pixel RGB565, reçu en 2 octets, poids fort en premier.
///
/// À ÉCRIRE.
///  - Reconstituer les 16 bits du pixel : (high << 8) | low (en u16).
///  - Un pixel RGB565 : 5 bits de rouge (bits 15 à 11), 6 de vert (10 à 5), 5 de bleu
///    (4 à 0). Extraire chaque composante avec un décalage et un masque, puis la ramener
///    sur 0..255 (le rouge vaut au plus 31 : multiplier par 255 et diviser par 31).
///  - Luminance : 0,30 R + 0,59 G + 0,11 B. Sans nombres à virgule :
///    (77 R + 150 G + 29 B) / 256 (77 + 150 + 29 = 256 ; diviser par 256 = décaler de 8).
///  Attention aux dépassements : faire les calculs en u32.
pub fn gray(high: u8, low: u8) -> u8 {
    let pixel = ((high as u16) << 8) + low as u16;

    let composante_r: u16 = pixel >> 11;
    let composante_g: u16 = (pixel & 0b0000011111111111) >> 5;
    let composante_b: u16 = pixel & 0b00000000000011111;

    let r_normalise: u32 = (composante_r * 255) as u32 / 31;
    let g_normalise: u32 = (composante_g * 255) as u32 / 63;
    let b_normalise: u32 = (composante_b * 255) as u32 / 31;

    let luminance: u32 = (77*r_normalise + 150*g_normalise + 29*b_normalise) / 256;

    return luminance as u8;
}

/// Lit l'image dans la FIFO de la caméra et la réduit en 32 x 24 niveaux de gris : chaque
/// pixel de la petite image est la moyenne d'un bloc de 10 x 10 pixels.
///
/// À ÉCRIRE. Une seule rangée de l'image doit être en mémoire à la fois :
///  - `camera.burst_read_fifo_chunks(FRAME_BYTES, &mut row, |r| { ... })` lit l'image par
///    morceaux de `row.len()` octets (une rangée de 640 octets si `row` est un tableau de
///    ROW_BYTES octets) et appelle la fermeture (closure) avec chaque morceau `r`, donc 240
///    fois, de la rangée du haut à celle du bas. Elle renvoie un Result : `.expect("SPI")`.
///  - Dans la fermeture : parcourir les pixels de la rangée, 2 octets par 2 octets
///    (`r.chunks_exact(2)`), et ajouter le gris de chaque pixel à la somme de son bloc :
///    un tableau de 32 sommes, une par colonne de la petite image (le pixel x tombe dans
///    la colonne x / BLOCK).
///  - Toutes les 10 rangées, un rang de la petite image est complet : chaque pixel est la
///    somme de son bloc divisée par 100 (10 x 10 pixels). Remettre les sommes à zéro.
///  L'idée : traiter les données au fur et à mesure qu'elles arrivent, sans tout garder.
pub fn read_small(camera: &mut Camera) -> SmallImage {
    let mut row = [0u8; ROW_BYTES];
    let mut small: SmallImage = [[0; SMALL_WIDTH]; SMALL_HEIGHT];
    let mut sommes = [0u32; SMALL_WIDTH];
    let mut y: usize = 0;

    camera.burst_read_fifo_chunks(FRAME_BYTES, &mut row, |r| {
        for (x, px) in r.chunks_exact(2).enumerate() {
            sommes[x / BLOCK] += gray(px[0], px[1]) as u32;
        }
        y += 1;

        if y % BLOCK == 0 {
            for c in 0..SMALL_WIDTH {
                small[y / BLOCK - 1][c] = sommes[c] as u8 / 100;
                sommes[c] = 0;
            }
        }
    }).expect("SPI");

    return small;
}

/// Prend une photo et la renvoie réduite en 32 x 24 niveaux de gris.
///
/// À ÉCRIRE : `camera.take_photo(delay)` (renvoie un Result) capture une image dans la
/// FIFO de la caméra ; ensuite, `read_small`.
pub fn capture(camera: &mut Camera, delay: &mut impl DelayMs<u16>) -> SmallImage {
    camera.take_photo(delay);
    let scaled_photo = read_small(camera);

    return scaled_photo;
}

/// Image prête pour le réseau : niveaux de gris centrés (moyenne 0) et mis à l'échelle
/// (écart moyen 1). Le réseau voit alors la même chose quelle que soit la luminosité de
/// la pièce ou le réglage d'exposition de la caméra.
///
/// À ÉCRIRE, en f32 :
///  - la moyenne m des 768 pixels ;
///  - l'écart moyen e : moyenne des |pixel - m| (plutôt que l'écart type : pas besoin de
///    racine carrée, qui n'existe pas en no_std sans bibliothèque) ;
///  - chaque pixel devient (pixel - m) / e. Attention à e = 0 (image uniforme) : diviser
///    par e.max(1.0).
///  Astuce : `image.iter().flatten()` parcourt tous les pixels d'un tableau 2D.
pub fn normalize(image: &SmallImage) -> [[f32; SMALL_WIDTH]; SMALL_HEIGHT] {
    
    let sum: u8 = image.iter().flatten().sum();
    let m: f32 = sum as f32 / (SMALL_HEIGHT * SMALL_WIDTH) as f32;
    
    let mut sum_e: f32 = 0.0;
    for pixel in image.iter().flatten() {
        let mut e = *pixel as f32 - m;
        if e < 0.0 {
            e = -e;
        }
        sum_e += e
    }
    let e_moyen: f32 = sum_e / (SMALL_HEIGHT * SMALL_WIDTH) as f32;
    
    let mut normalise: [[f32; _]; _] = [[0.0; SMALL_WIDTH]; SMALL_HEIGHT];

    for i in 0..SMALL_WIDTH {
        for j in 0..SMALL_HEIGHT {
            normalise[i][j] = (image[i][j] as f32 - m) / e_moyen.max(1.0);
        }
    }

    return normalise;
}

/// Affiche la petite image en caractères, du plus sombre au plus clair. Le contraste
/// est étiré (min -> noir, max -> blanc) pour l'affichage seulement. Chaque pixel est
/// affiché sur 2 caractères, qui sont deux fois plus hauts que larges. FOURNI.
pub fn print_ascii(image: &SmallImage) {
    const LEVELS: &[u8] = b" .:-=+*#%@";
    let min = image.iter().flatten().copied().min().unwrap_or(0) as u32;
    let max = image.iter().flatten().copied().max().unwrap_or(255) as u32;
    let range = (max - min).max(1);
    println!("+{=str}+", "----------------------------------------------------------------");
    for row in image {
        let mut line = [b' '; 2 * SMALL_WIDTH];
        for (x, &v) in row.iter().enumerate() {
            let level = (v as u32 - min) * (LEVELS.len() as u32 - 1) / range;
            line[2 * x] = LEVELS[level as usize];
            line[2 * x + 1] = LEVELS[level as usize];
        }
        println!("|{=str}|", core::str::from_utf8(&line).unwrap_or(""));
    }
    println!("+{=str}+", "----------------------------------------------------------------");
}

/// Envoie la photo complète (couleur) dans la sortie (et donc dans output.log), une ligne
/// par rangée de pixels, entre deux marqueurs : à appeler juste après `camera.take_photo`.
/// Sur le PC, après Ctrl+C : python voir_image.py -> image.bmp. FOURNI.
pub fn dump_rgb565(camera: &mut Camera) {
    let mut row = [0u8; ROW_BYTES];
    println!("IMAGE DEBUT {} {}", WIDTH, HEIGHT);
    camera
        .burst_read_fifo_chunks(FRAME_BYTES, &mut row, |r| println!("L {=[u8]:02x}", r))
        .expect("SPI");
    println!("IMAGE FIN");
}

/// Envoie la petite image dans la sortie. Sur le PC, après Ctrl+C : python voir_image.py
/// -> petite_image.bmp (agrandie 10 fois). FOURNI.
pub fn dump_small(image: &SmallImage) {
    println!("PETITE IMAGE DEBUT {} {}", SMALL_WIDTH, SMALL_HEIGHT);
    for row in image {
        println!("G {=[u8]:02x}", &row[..]);
    }
    println!("PETITE IMAGE FIN");
}
