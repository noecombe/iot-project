// Le réseau de neurones (Burn) : réseau convolutif 2D sur la petite image.
//
// À ÉCRIRE ENTIÈREMENT (seul le type du backend est fourni). Les couches sont en 2D
// (Conv2d, MaxPool2d) : l'image a une hauteur et une largeur.
//
// Architecture à construire :
//
//   entrée [24, 32] (image normalisée)
//     -> [1, 1, 24, 32]          batch, canaux, hauteur, largeur (`unsqueeze`)
//     -> Conv2d 3 x 3, 8 filtres  -> [1, 8, 22, 30]
//     -> LeakyReLU
//     -> MaxPool2d 2 x 2           -> [1, 8, 11, 15]
//     -> Conv2d 3 x 3, 16 filtres -> [1, 16, 9, 13]
//     -> LeakyReLU
//     -> MaxPool2d 2 x 2           -> [1, 16, 4, 6]
//     -> [1, 384]                  on garde la dimension batch (`flatten`)
//     -> Linear 384 -> 3           -> [1, 3]
//     -> [3]                       les 3 scores (`reshape([-1])`)
//
// Pourquoi LeakyReLU et pas ReLU ? ReLU met à 0 tout ce qui est négatif. Avec un taux
// d'apprentissage assez grand pour apprendre en quelques dizaines de photos, une mise à
// jour peut rendre une convolution négative pour toutes les images : plus rien ne passe,
// et le réseau répond 1/3 partout (observé sur la carte). LeakyReLU laisse passer 0,1 x
// pour x < 0 : un neurone n'est jamais complètement éteint.
//
// Étapes :
//  1. La structure `Model<B: Backend>`, avec `#[derive(Module, Debug)]` : une couche par
//     champ. Les types sont dans burn::nn : `conv::Conv2d<B>`, `pool::MaxPool2d`,
//     `LeakyRelu`, `Linear<B>`.
//  2. La configuration `ModelConfig`, avec `#[derive(Config, Debug)]` : la taille de
//     l'image (hauteur, largeur), le nombre de classes, et les tailles que l'on veut
//     pouvoir changer (nombres de filtres, taille des noyaux...), avec `#[config(default = ...)]`.
//  3. `ModelConfig::init(&self, device) -> Model<B>` : crée chaque couche à partir de sa
//     configuration, par exemple :
//        Conv2dConfig::new([canaux d'entrée, filtres], [3, 3]).init(device)
//        MaxPool2dConfig::new([2, 2]).init()           (pas = taille, par défaut)
//        LeakyReluConfig::new().with_negative_slope(0.1).init()
//        LinearConfig::new(entrées, sorties).init(device)
//     L'entrée de Linear (384) doit être CALCULÉE à partir de la configuration, pour
//     chaque dimension : convolution sans bord (padding) : L -> L - (noyau - 1) ;
//     max-pooling : L -> L / 2 (division entière).
//  4. `Model::forward(&self, x: Tensor<B, 2>) -> Tensor<B, 1>` : applique les couches dans
//     l'ordre (méthode `forward` de chaque couche), avec les changements de forme
//     ci-dessus. Mettre la forme attendue en commentaire à chaque ligne.
//
// Documentation : https://docs.rs/burn (chercher Conv2dConfig, MaxPool2dConfig,
// LeakyReluConfig, LinearConfig, et Tensor pour unsqueeze, flatten, reshape).

/// Backend utilisé sur la carte : NdArray (CPU, sans std) + Autodiff (calcul des gradients)
pub type ModelBackend = burn::backend::Autodiff<burn::backend::NdArray>;
