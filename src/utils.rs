// Initialisation de la carte : FOURNI, NE PAS MODIFIER.
//
// Horloge à 100 MHz, LED verte (PB0), jaune (PE1) et rouge (PB14), bouton bleu
// (PC13, interruption EXTI15_10 à l'appui ET au relâchement, pour mesurer la
// durée d'un appui), et la caméra du shield :
//  - SPI1 (PA5 = SCK, PA6 = MISO, PB5 = MOSI, PD15 = CS) vers l'ArduChip, qui
//    capture l'image et la garde dans sa mémoire (FIFO) ;
//  - I2C1 (PB6 = SCL, PB7 = SDA, 100 kHz) vers le capteur OV2640, pour sa
//    configuration.

use arducam::ArduCam;
use hal::{
    delay::DelayFromCountDownTimer,
    gpio::{Edge, ExtiPin, Input, Output, PB0, PB14, PC13, PD15, PE1, PushPull},
    i2c::I2c,
    pac,
    prelude::*,
    spi::{self, Enabled, Spi},
    timer::Timer,
};
use stm32h7xx_hal as hal;

/// Fréquence du processeur (et du compteur de cycles DWT)
pub const CPU_HZ: u32 = 100_000_000;
/// Fréquence du bus SPI vers la caméra
pub const SPI_HZ: u32 = 6_000_000;

/// La caméra : bus SPI, bus I2C et broche CS (chip select) du SPI
pub type Camera = ArduCam<Spi<pac::SPI1, Enabled, u8>, I2c<pac::I2C1>, PD15<Output<PushPull>>>;
/// Temporisation (delay_ms), à partir du timer TIM2
pub type Delay = DelayFromCountDownTimer<Timer<pac::TIM2>>;

/// Les trois LED : verte = pierre (classe 0), jaune = feuille (1), rouge = ciseaux (2)
pub struct Leds {
    pub green: PB0<Output<PushPull>>,
    pub yellow: PE1<Output<PushPull>>,
    pub red: PB14<Output<PushPull>>,
}

impl Leds {
    /// Éteint les trois LED
    pub fn off(&mut self) {
        self.green.set_low();
        self.yellow.set_low();
        self.red.set_low();
    }

    /// Allume seulement la LED d'une classe : verte = 0, jaune = 1, rouge = 2
    pub fn show(&mut self, class: usize) {
        self.off();
        match class {
            0 => self.green.set_high(),
            1 => self.yellow.set_high(),
            _ => self.red.set_high(),
        }
    }

    /// Allume la LED d'une classe, ou les trois si `class` vaut None ; ou les éteint
    pub fn set(&mut self, class: Option<usize>, on: bool) {
        match (class, on) {
            (Some(c), true) => self.show(c),
            (None, true) => {
                self.green.set_high();
                self.yellow.set_high();
                self.red.set_high();
            }
            (_, false) => self.off(),
        }
    }
}

/// Oriente l'image, par le capteur lui-même, pour que toutes les caméras donnent la même
/// vue. À appeler après `configure`, avec le PID lu par `test_i2c`.
///
/// Il existe deux versions du module ArduCAM Mini 2MP Plus :
///  - carte UC-474 (OV2640 PID 0x42) : la référence ;
///  - carte UC-C78 (OV2640 PID 0x41) : capteur monté tourné de 180°, donc image à
///    l'envers ET inversée gauche-droite par rapport à l'UC-474.
/// `mirror_view` : vue en miroir (comme un selfie : la main bouge du même côté à
/// l'écran) ou vue réelle (ce que voit vraiment la caméra).
///
/// Registre REG04 de la banque « capteur » de l'OV2640 : 0x20 (bits par défaut),
/// + 0x80 | 0x08 pour le miroir horizontal (HFLIP, avec HREF),
/// + 0x40 | 0x10 pour le retournement vertical (VFLIP, avec VREF : garde les couleurs).
pub fn set_orientation(camera: &mut Camera, pid: u8, mirror_view: bool) {
    let rotated = pid == 0x41;
    // UC-474 : HFLIP donne la vue miroir. UC-C78 : tourné de 180°, il faut en plus
    // retourner verticalement, et inverser le choix gauche-droite.
    let hflip = mirror_view != rotated;
    let vflip = rotated;
    let reg04 = 0x20 | if hflip { 0x80 | 0x08 } else { 0 } | if vflip { 0x40 | 0x10 } else { 0 };
    camera.i2c_write(0xFF, 0x01).expect("I2C"); // banque des registres du capteur
    camera.i2c_write(0x04, reg04).expect("I2C");
    camera.i2c_write(0xFF, 0x00).expect("I2C"); // retour à la banque DSP
}

pub fn init(mut dp: pac::Peripherals) -> (Delay, Leds, PC13<Input>, Camera) {
    // Alimentation et horloges. Le SPI1 est cadencé par PLL1_Q (48 MHz), divisé
    // ensuite par une puissance de 2 pour obtenir SPI_HZ (48 / 8 = 6 MHz).
    let pwrcfg = dp.PWR.constrain().freeze();
    let ccdr = dp
        .RCC
        .constrain()
        .sys_ck(CPU_HZ.Hz())
        .pll1_q_ck(48.MHz())
        .freeze(pwrcfg, &dp.SYSCFG);

    let delay = DelayFromCountDownTimer::new(dp.TIM2.timer(
        1.kHz(),
        ccdr.peripheral.TIM2,
        &ccdr.clocks,
    ));

    // GPIO
    let gpioa = dp.GPIOA.split(ccdr.peripheral.GPIOA);
    let gpiob = dp.GPIOB.split(ccdr.peripheral.GPIOB);
    let gpioc = dp.GPIOC.split(ccdr.peripheral.GPIOC);
    let gpiod = dp.GPIOD.split(ccdr.peripheral.GPIOD);
    let gpioe = dp.GPIOE.split(ccdr.peripheral.GPIOE);

    let mut leds = Leds {
        green: gpiob.pb0.into_push_pull_output(),
        yellow: gpioe.pe1.into_push_pull_output(),
        red: gpiob.pb14.into_push_pull_output(),
    };
    leds.off();

    let mut btn = gpioc.pc13.into_floating_input();
    btn.make_interrupt_source(&mut dp.SYSCFG);
    btn.trigger_on_edge(&mut dp.EXTI, Edge::RisingFalling);
    btn.enable_interrupt(&mut dp.EXTI);

    // SPI1 vers l'ArduChip (image)
    let sck = gpioa.pa5.into_alternate();
    let miso = gpioa.pa6.into_alternate();
    let mosi = gpiob.pb5.into_alternate();
    let mut cs = gpiod.pd15.into_push_pull_output();
    cs.set_high();
    let spi = dp.SPI1.spi(
        (sck, miso, mosi),
        spi::MODE_0,
        SPI_HZ.Hz(),
        ccdr.peripheral.SPI1,
        &ccdr.clocks,
    );

    // I2C1 vers le capteur OV2640 (configuration)
    let scl = gpiob.pb6.into_alternate_open_drain();
    let sda = gpiob.pb7.into_alternate_open_drain();
    let i2c = dp
        .I2C1
        .i2c((scl, sda), 100.kHz(), ccdr.peripheral.I2C1, &ccdr.clocks);

    let camera = ArduCam::new(spi, i2c, cs);

    (delay, leds, btn, camera)
}
