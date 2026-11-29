// ============================================================================
// IA EMBARQUÉE : TRAITEMENT D'IMAGE — PROJET
//
// Pierre-feuille-ciseaux : la carte apprend à reconnaître 3 gestes de la main, à
// partir des photos de la caméra, avec un réseau de neurones entraîné sur la carte.
//
// Le programme final :
//  Bouton bleu :
//   - appui court : photo, après un compte à rebours de 3 s (la LED clignote) ;
//   - appui long (1 s) : changer de mode (entraînement / reconnaissance). Le fond est
//     alors mémorisé de nouveau : retirer la main.
//  Mode entraînement : la LED allumée indique le geste à montrer (verte = pierre,
//  jaune = feuille, rouge = ciseaux) ; chaque photo sert à entraîner le réseau.
//  Mode reconnaissance : chaque photo donne les probabilités des 3 gestes, et la LED
//  du geste reconnu s'allume.
//
// Étapes (jalons), à montrer à l'enseignant au fur et à mesure :
//  1. L'image de la carte : la photo réduite en 32 x 24 s'affiche en caractères,
//     dans le bon sens, et change quand on bouge la main (image.rs).
//  2. Le bouton : appui court = photo après le compte à rebours, appui long =
//     changement de mode (RTIC, ici).
//  3. Le fond : une photo sans main est refusée (« pas de main »), une photo avec une
//     main est acceptée (detection.rs).
//  4. Le réseau : la reconnaissance tourne et affiche les probabilités des 3 gestes
//     (environ 1/3 chacune avant l'entraînement) (model.rs, ici).
//  5. L'entraînement : la perte diminue, et les 3 gestes sont reconnus dans la pose
//     utilisée pour l'entraînement (ici).
//  6. La révision : les photos d'entraînement sont gardées et revues (memory.rs, ici).
//
// Modules :
//  - utils.rs     : initialisation de la carte, LED, orientation de la caméra. FOURNI.
//  - image.rs     : lecture de la photo en flux, niveaux de gris, réduction en 32 x 24,
//                   normalisation (à écrire) ; affichage en caractères (fourni).
//  - detection.rs : image du fond, différence avec le fond. À ÉCRIRE (en partie).
//  - model.rs     : le réseau de neurones convolutif. À ÉCRIRE.
//  - memory.rs    : photos d'entraînement gardées pour les revoir. À ÉCRIRE (en partie).
//  - ici          : RTIC (bouton, modes), boucle principale. À ÉCRIRE (init est fourni).
//
// Pour voir une image sur le PC : SEND_SMALL_PHOTO ou SEND_FULL_PHOTO à true, puis
// après Ctrl+C : python voir_image.py
//
//  Toujours lancer avec : cargo run --release
// ============================================================================

#![no_main]
#![no_std]
// Pendant le projet : pas d'avertissement pour ce qui n'est pas encore utilisé.
// À ENLEVER quand tout est écrit, puis corriger les avertissements qui restent.
#![allow(dead_code, unused_imports)]

extern crate alloc;

mod detection;
mod image;
mod memory;
mod model;
mod utils;

use arducam::OV2640_QVGA;
use cortex_m::peripheral::DWT;
use hal::{
    gpio::{ExtiPin, Input, PC13},
    prelude::*,
};
use stm32h7xx_hal as hal;

use defmt::println;
use defmt_rtt as _;
use panic_probe as _;

use embedded_alloc::LlffHeap as EmbeddedAllocator;

use utils::{CPU_HZ, Camera, Delay, Leds};

// Imports dont vous aurez besoin plus tard (réseau, entraînement, probabilités) :
// use alloc::vec::Vec;
// use burn::{
//     module::AutodiffModule,
//     nn::loss::CrossEntropyLossConfig,
//     optim::{AdamConfig, GradientsParams, Optimizer},
//     tensor::{Tensor, activation::softmax},
// };
// use memory::Memory;
// use model::{Model, ModelBackend, ModelConfig};

#[global_allocator]
static ALLOCATOR: EmbeddedAllocator = EmbeddedAllocator::empty();

/// Les gestes, dans l'ordre des classes (et des LED : verte, jaune, rouge)
const GESTURES: [&str; 3] = ["pierre", "feuille", "ciseaux"];
/// Taux d'apprentissage : peu de photos, il ne doit pas être trop petit
const LEARNING_RATE: f64 = 1e-2;
/// Photos d'entraînement gardées en mémoire, pour les revoir (768 octets chacune)
const MEMORY_SIZE: usize = 60;
/// Photos de la mémoire revues après chaque nouvelle photo (une étape d'entraînement chacune)
const REHEARSAL: usize = 2;
/// Rebonds du bouton : changements plus rapprochés que ça ignorés (50 ms)
const DEBOUNCE_CYCLES: u32 = CPU_HZ / 20;
/// Durée à partir de laquelle un appui est « long » : 1 s
const LONG_PRESS_CYCLES: u32 = CPU_HZ;
/// Vue en miroir (comme un selfie : la main bouge du même côté à l'écran) ou vue réelle.
/// L'orientation est corrigée automatiquement selon la version de la caméra.
const MIRROR_VIEW: bool = true;
/// Mise au point : envoyer chaque petite image (32 x 24) dans output.log, pour la voir
/// sur le PC (voir_image.py -> petite_image.bmp)
const SEND_SMALL_PHOTO: bool = false;
/// Mise au point : après chaque photo, envoyer aussi une photo complète en couleur
/// (voir_image.py -> image.bmp). Environ 1 s de plus par photo.
const SEND_FULL_PHOTO: bool = false;

/// Durée en millisecondes depuis `start` (compteur de cycles). Attention : le compteur
/// fait le tour en 43 s à 100 MHz.
fn ms_since(start: u32) -> u32 {
    DWT::cycle_count().wrapping_sub(start) / (CPU_HZ / 1000)
}

// ============================================================================
// L'APPLICATION RTIC : À ÉCRIRE ET À ASSEMBLER
//
// Tout ce qui suit est à écrire. Les blocs nécessaires sont décrits ci-dessous ; le code
// déjà prêt (ressources locales, init, tas pour Burn) est donné en commentaire : à vous
// de le recopier au bon endroit et d'assembler les blocs pour former l'application.
//
// Tant que l'application n'existe pas, le programme ne se construit pas : pas de point
// d'entrée (erreur « undefined symbol: main »). Pour le jalon 1, il suffit des blocs A, B (vide), C, D et E ; le bloc F et
// le contenu de B viennent au jalon 2.
//
// ---------------------------------------------------------------------------
// A. L'application
//
//   Un module (par exemple `app`) précédé de l'attribut :
//       #[rtic::app(device = hal::pac, peripherals = true)]
//   Tous les blocs suivants (B à F) sont DANS ce module. Commencer le module par
//   `use super::*;` pour y voir tout ce qui est défini plus haut (constantes, modules,
//   types, `ms_since`...).

#[rtic::app(device = hal::pac, peripherals = true)]
mod app {
    use super::*;

//
// ---------------------------------------------------------------------------
// B. Les ressources partagées
//
//   Une structure marquée #[shared] : une ressource par champ. Ce sont les données
//   utilisées à la fois par `idle` et par la tâche du bouton : par exemple le mode
//   (entraînement ou reconnaissance) et « photo demandée ». Les tâches qui s'en servent
//   les nomment dans leur attribut (shared = [...]) et les lisent ou les modifient avec
//   `lock`. Au jalon 1, la structure peut rester vide.

    #[shared]
    struct Shared {
        training_mode: bool,
        photo_asked: bool
    }

// ---------------------------------------------------------------------------
// C. Les ressources locales (FOURNI)
//
//   Une structure marquée #[local] : chaque ressource locale appartient à une seule
//   tâche. À vous de voir laquelle utilise quoi.
//
//       delay: Delay,
//       leds: Leds,
//       btn: PC13<Input>,
//       camera: Camera,

    #[local]
    struct Local {
        delay: Delay,
        leds: Leds,
        btn: PC13<Input>,
        camera: Camera
    }

//
// ---------------------------------------------------------------------------
// D. L'initialisation (FOURNI, sauf les ressources partagées)
//
//   Une fonction marquée #[init], qui prend un `init::Context` et renvoie les deux
//   structures (partagées, locales). Elle prépare la carte, vérifie la caméra, puis
//   donne la valeur initiale de chaque ressource. Son contenu :
//
    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        let mut cp = cx.core;
        // Compteur de cycles : durée des appuis sur le bouton et mesure des durées
        cp.DCB.enable_trace();
        cp.DWT.enable_cycle_counter();

        let (mut delay, leds, btn, mut camera) = utils::init(cx.device);

        // Vérification de la caméra : liaison SPI (ArduChip), puis capteur OV2640 (I2C)
        camera.reset(&mut delay).expect("SPI");
        let echo = camera.test_spi(0x55).expect("SPI");
        if echo != 0x55 {
            panic!("Camera : liaison SPI defectueuse (ecrit 0x55, relu 0x{:02X})", echo);
        }
        let (vid, pid) = camera.test_i2c().expect("I2C");
        if vid != 0x26 || (pid != 0x42 && pid != 0x41) {
            panic!("Camera : capteur OV2640 non detecte (VID 0x{:02X}, PID 0x{:02X})", vid, pid);
        }
        camera.init(&mut delay).expect("I2C");
        camera.configure(&OV2640_QVGA, &mut delay).expect("I2C");
        utils::set_orientation(&mut camera, pid, MIRROR_VIEW);
        println!(
            "Camera prete (OV2640, PID 0x{=u8:02X} = carte {=str}, 320 x 240, RGB565, vue {=str})",
            pid,
            if pid == 0x41 { "UC-C78" } else { "UC-474" },
            if MIRROR_VIEW { "miroir" } else { "reelle" }
        );
    
    
//
//   Puis, à écrire : renvoyer les deux structures, avec la valeur initiale de chaque
//   ressource partagée et de chaque ressource locale.
//
        (
            Shared {
                training_mode: false,
                photo_asked: false
            },
            Local {
                delay,
                leds,
                btn,
                camera
            }
        )
    }

// ---------------------------------------------------------------------------
// E. La boucle principale : la tâche de fond `idle`
//
//   Une fonction marquée #[idle(...)], qui prend un `idle::Context` et ne se termine
//   jamais (type de retour `!`). L'attribut nomme les ressources dont elle se sert :
//   local = [...] et shared = [...]. On les retrouve dans `cx.local` et `cx.shared`.

    #[idle(local = [delay, leds, btn, camera], shared = [training_mode, photo_asked])]
    fn idle(mut cx: idle::Context) -> ! {
//
//   Tout au début de `idle`, avant toute utilisation de Burn : le tas (heap), 480 Ko de
//   la RAM (la pile est dans la DTCM, voir memory.x). Pic mesuré pendant une étape
//   d'entraînement : ~140 Ko. FOURNI :
//
        {
            use core::mem::MaybeUninit;
            const ALLOCATION_BUFFER_SIZE: usize = 480 * 1024;
            static mut ALLOCATION_BUFFER: [MaybeUninit<u8>; ALLOCATION_BUFFER_SIZE] =
                [MaybeUninit::uninit(); ALLOCATION_BUFFER_SIZE];
            unsafe {
             ALLOCATOR.init(&raw mut ALLOCATION_BUFFER as usize, ALLOCATION_BUFFER_SIZE);
            }
        }
//
//   Ensuite, la boucle principale (`loop`), en suivant les jalons :

        loop {

//
//   Jalon 1 : en boucle, prendre une photo réduite (image::capture) et l'afficher
//     (image::print_ascii). Vérifier que l'image est dans le bon sens et qu'elle
//     change quand on bouge la main. Ensuite, ne prendre une photo qu'à la demande.
//

            let img = image::capture(cx.local.camera, cx.local.delay);
            image::print_ascii(&img);

//   Jalon 2 : à chaque tour de boucle, lire les ressources partagées (lock) :
//     - mode changé (appui long) : afficher le mode. En entraînement, allumer la LED
//       du premier geste à montrer (leds.show(classe)) ;
//     - photo demandée (appui court) : compte à rebours de 3 s (faire clignoter la
//       LED du geste attendu en entraînement, les trois en reconnaissance :
//       leds.set(...)), puis photo, puis remettre la demande à false.
//     Sinon, attendre un peu (delay.delay_ms(10u32)) avant le tour suivant.

            let training_mode = cx.shared.training_mode.lock(|training_mode| *training_mode);
            let photo_asked = cx.shared.photo_asked.lock(|photo_asked| *photo_asked);


//
//   Jalon 3 : mémoriser le fond au démarrage et à chaque changement de mode
//     (detection::learn_background), après avoir laissé 2 s pour retirer la main.
//     Après chaque photo, la refuser si l'écart au fond (detection::mean_abs_diff)
//     ne dépasse pas detection::PRESENT (à mesurer).
//
//   Jalon 4 : créer le réseau (ModelConfig, model.rs) avant la boucle. En mode
//     reconnaissance : image::normalize, puis un Tensor (Tensor::from_floats), puis
//     le modèle sans Autodiff (`model.valid().forward(t.inner())`), puis les
//     probabilités (softmax) et la classe prédite (argmax). Afficher les
//     probabilités des 3 gestes, et allumer la LED du geste reconnu 2 s.
//
//   Jalon 5 : en mode entraînement, une étape d'entraînement avec la photo et la
//     classe attendue (perte : entropie croisée, CrossEntropyLossConfig ;
//     optimiseur : Adam, AdamConfig ; propagation avant, perte, rétropropagation
//     avec `backward`, puis `optimizer.step`), afficher la perte, puis passer au
//     geste suivant (pierre -> feuille -> ciseaux -> pierre...) et allumer sa LED.
//     Astuce : une fermeture (closure) `train_step(model, photo, classe)` qui renvoie
//     le nouveau modèle et la perte évite d'écrire deux fois l'étape d'entraînement
//     (elle servira aussi au jalon 6).
//
//   Jalon 6 : après chaque étape d'entraînement, revoir REHEARSAL photos tirées au
//     hasard dans la mémoire (memory.rs), puis y ajouter la nouvelle photo.
//
// ---------------------------------------------------------------------------
// F. La tâche du bouton bleu (jalon 2)
//
//   Le bouton déclenche l'interruption EXTI15_10 à l'appui ET au relâchement (voir
//   utils.rs). Une tâche RTIC liée à cette interruption : attribut
//   #[task(binds = ..., local = [...], shared = [...])]. Au début de la tâche, effacer
//   le drapeau d'interruption ; anti-rebond avec le compteur de cycles (ignorer les
//   changements moins de DEBOUNCE_CYCLES après le précédent).
//    - Appui (`btn.is_high()`) : retenir l'instant de l'appui.
//    - Relâchement : durée = maintenant - instant de l'appui (`wrapping_sub`). Au moins
//      LONG_PRESS_CYCLES : appui long, changer de mode ; sinon : appui court, demander
//      une photo.
//   Les variables qui doivent garder leur valeur d'une interruption à l'autre (instant
//   du dernier changement, instant de l'appui...) sont des ressources locales déclarées
//   directement dans l'attribut, avec leur valeur initiale : nom: type = valeur.
//   Attention : tant que cette tâche n'existe pas, un appui sur le bouton bloque le
//   programme (interruption sans tâche) : débrancher et rebrancher l'USB.
// ============================================================================
        }
    }
}