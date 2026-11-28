#![no_std]

use core::fmt::Debug;
use stm32h7xx_hal::hal::{
    blocking::{delay, i2c, spi},
    digital::v2::OutputPin,
};

const SENSOR_ADDRESS: u8 = 0x30;

const OV2640_CHIPID_HIGH: u8 = 0x0A;
const OV2640_CHIPID_LOW: u8 = 0x0B;

pub const OV2640_QVGA: [[u8; 2]; 193] = [
    [0xff, 0x0],
    [0x2c, 0xff],
    [0x2e, 0xdf],
    [0xff, 0x1],
    [0x3c, 0x32],
    [0x11, 0x0],
    [0x9, 0x2],
    [0x4, 0xa8],
    [0x13, 0xe5],
    [0x14, 0x48],
    [0x2c, 0xc],
    [0x33, 0x78],
    [0x3a, 0x33],
    [0x3b, 0xfb],
    [0x3e, 0x0],
    [0x43, 0x11],
    [0x16, 0x10],
    [0x39, 0x2],
    [0x35, 0x88],
    [0x22, 0xa],
    [0x37, 0x40],
    [0x23, 0x0],
    [0x34, 0xa0],
    [0x6, 0x2],
    [0x6, 0x88],
    [0x7, 0xc0],
    [0xd, 0xb7],
    [0xe, 0x1],
    [0x4c, 0x0],
    [0x4a, 0x81],
    [0x21, 0x99],
    [0x24, 0x40],
    [0x25, 0x38],
    [0x26, 0x82],
    [0x5c, 0x0],
    [0x63, 0x0],
    [0x46, 0x22],
    [0xc, 0x3a],
    [0x5d, 0x55],
    [0x5e, 0x7d],
    [0x5f, 0x7d],
    [0x60, 0x55],
    [0x61, 0x70],
    [0x62, 0x80],
    [0x7c, 0x5],
    [0x20, 0x80],
    [0x28, 0x30],
    [0x6c, 0x0],
    [0x6d, 0x80],
    [0x6e, 0x0],
    [0x70, 0x2],
    [0x71, 0x94],
    [0x73, 0xc1],
    [0x3d, 0x34],
    [0x12, 0x4],
    [0x5a, 0x57],
    [0x4f, 0xbb],
    [0x50, 0x9c],
    [0xff, 0x0],
    [0xe5, 0x7f],
    [0xf9, 0xc0],
    [0x41, 0x24],
    [0xe0, 0x14],
    [0x76, 0xff],
    [0x33, 0xa0],
    [0x42, 0x20],
    [0x43, 0x18],
    [0x4c, 0x0],
    [0x87, 0xd0],
    [0x88, 0x3f],
    [0xd7, 0x3],
    [0xd9, 0x10],
    [0xd3, 0x82],
    [0xc8, 0x8],
    [0xc9, 0x80],
    [0x7c, 0x0],
    [0x7d, 0x0],
    [0x7c, 0x3],
    [0x7d, 0x48],
    [0x7d, 0x48],
    [0x7c, 0x8],
    [0x7d, 0x20],
    [0x7d, 0x10],
    [0x7d, 0xe],
    [0x90, 0x0],
    [0x91, 0xe],
    [0x91, 0x1a],
    [0x91, 0x31],
    [0x91, 0x5a],
    [0x91, 0x69],
    [0x91, 0x75],
    [0x91, 0x7e],
    [0x91, 0x88],
    [0x91, 0x8f],
    [0x91, 0x96],
    [0x91, 0xa3],
    [0x91, 0xaf],
    [0x91, 0xc4],
    [0x91, 0xd7],
    [0x91, 0xe8],
    [0x91, 0x20],
    [0x92, 0x0],
    [0x93, 0x6],
    [0x93, 0xe3],
    [0x93, 0x3],
    [0x93, 0x3],
    [0x93, 0x0],
    [0x93, 0x2],
    [0x93, 0x0],
    [0x93, 0x0],
    [0x93, 0x0],
    [0x93, 0x0],
    [0x93, 0x0],
    [0x93, 0x0],
    [0x93, 0x0],
    [0x96, 0x0],
    [0x97, 0x8],
    [0x97, 0x19],
    [0x97, 0x2],
    [0x97, 0xc],
    [0x97, 0x24],
    [0x97, 0x30],
    [0x97, 0x28],
    [0x97, 0x26],
    [0x97, 0x2],
    [0x97, 0x98],
    [0x97, 0x80],
    [0x97, 0x0],
    [0x97, 0x0],
    [0xa4, 0x0],
    [0xa8, 0x0],
    [0xc5, 0x11],
    [0xc6, 0x51],
    [0xbf, 0x80],
    [0xc7, 0x10],
    [0xb6, 0x66],
    [0xb8, 0xa5],
    [0xb7, 0x64],
    [0xb9, 0x7c],
    [0xb3, 0xaf],
    [0xb4, 0x97],
    [0xb5, 0xff],
    [0xb0, 0xc5],
    [0xb1, 0x94],
    [0xb2, 0xf],
    [0xc4, 0x5c],
    [0xa6, 0x0],
    [0xa7, 0x20],
    [0xa7, 0xd8],
    [0xa7, 0x1b],
    [0xa7, 0x31],
    [0xa7, 0x0],
    [0xa7, 0x18],
    [0xa7, 0x20],
    [0xa7, 0xd8],
    [0xa7, 0x19],
    [0xa7, 0x31],
    [0xa7, 0x0],
    [0xa7, 0x18],
    [0xa7, 0x20],
    [0xa7, 0xd8],
    [0xa7, 0x19],
    [0xa7, 0x31],
    [0xa7, 0x0],
    [0xa7, 0x18],
    [0x7f, 0x0],
    [0xe5, 0x1f],
    [0xe1, 0x77],
    [0xdd, 0x7f],
    [0xc2, 0xe],
    [0xff, 0x0],
    [0xe0, 0x4],
    [0xc0, 0xc8],
    [0xc1, 0x96],
    [0x86, 0x3d],
    [0x51, 0x90],
    [0x52, 0x2c],
    [0x53, 0x0],
    [0x54, 0x0],
    [0x55, 0x88],
    [0x57, 0x0],
    [0x50, 0x92],
    [0x5a, 0x50],
    [0x5b, 0x3c],
    [0x5c, 0x0],
    [0xd3, 0x4],
    [0xe0, 0x0],
    [0xff, 0x0],
    [0x5, 0x0],
    [0xda, 0x8],
    [0xd7, 0x3],
    [0xe0, 0x0],
    [0x5, 0x0],
];

pub const BMP_HEADER: [u8; 66] = [
    // BMP header : 14 bytes
    0x42, 0x4D, // BM
    0x42, 0x58, 0x02, 0x00, // Size : 153666 bytes
    0x00, 0x00, // Application
    0x00, 0x00, // Application
    0x42, 0x00, 0x00, 0x00, // Offset : 66 bytes
    // DIB Header : 52 bytes
    0x28, 0x00, 0x00, 0x00, // DIB Header size : 40 bytes
    0x40, 0x01, 0x00, 0x00, // Image width : 320 px
    0xF0, 0x00, 0x00, 0x00, // Image height : 240 px
    0x01, 0x00, // Color plane : 1
    0x10, 0x00, // Bits per pixel : 16 bits
    0x03, 0x00, 0x00, 0x00, // Compression method : 3 (BITFIELDS)
    0x00, 0x58, 0x02, 0x00, // Raw Bitmap size : 153600 bytes
    0xC4, 0x0E, 0x00, 0x00, // Horizontal resolution : 3780 px/m
    0xC4, 0x0E, 0x00, 0x00, // Vertical resolution : 3780 px/m
    0x00, 0x00, 0x00, 0x00, // Colors in palette : 0 (256)
    0x00, 0x00, 0x00, 0x00, // Importants colors : 0
    // Bit masks
    0x00, 0xF8, 0x00, 0x00, // Red mask :   1111 1000  0000 0000
    0xE0, 0x07, 0x00, 0x00, // Green mask : 0000 0111  1110 0000
    0x1F, 0x00, 0x00, 0x00, // Blue mask :  0000 0000  0001 1111
];

#[repr(u8)]
pub enum ArduChipRegisters {
    Test = 0x00,
    Fifo = 0x04,
    BurstFifoRead = 0x3C,
    Trig = 0x41,
    FifoSize1 = 0x42,
    FifoSize2 = 0x43,
    FifoSize3 = 0x44,
}

impl From<ArduChipRegisters> for u8 {
    fn from(value: ArduChipRegisters) -> Self {
        value as Self
    }
}

pub enum Error<S: spi::Write<u8> + spi::Transfer<u8>, I: i2c::Write + i2c::WriteRead, P: OutputPin>
where
    <S as spi::Write<u8>>::Error: Debug,
    <S as spi::Transfer<u8>>::Error: Debug,
    <I as i2c::Write>::Error: Debug,
    <I as i2c::WriteRead>::Error: Debug,
    <P as OutputPin>::Error: Debug,
{
    CsHigh(<P as OutputPin>::Error),
    CsLow(<P as OutputPin>::Error),
    I2cRead(<I as i2c::WriteRead>::Error),
    I2cWrite(<I as i2c::Write>::Error),
    SpiRead(<S as spi::Transfer<u8>>::Error),
    SpiWrite(<S as spi::Write<u8>>::Error),
}

impl<S: spi::Write<u8> + spi::Transfer<u8>, I: i2c::Write + i2c::WriteRead, P: OutputPin> Debug
    for Error<S, I, P>
where
    <S as spi::Write<u8>>::Error: Debug,
    <S as spi::Transfer<u8>>::Error: Debug,
    <I as i2c::Write>::Error: Debug,
    <I as i2c::WriteRead>::Error: Debug,
    <P as OutputPin>::Error: Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::CsHigh(e) => f.debug_tuple("CS high").field(e).finish(),
            Self::CsLow(e) => f.debug_tuple("CS low").field(e).finish(),
            Self::I2cRead(e) => f.debug_tuple("I2C read").field(e).finish(),
            Self::I2cWrite(e) => f.debug_tuple("I2C write").field(e).finish(),
            Self::SpiRead(e) => f.debug_tuple("SPI read").field(e).finish(),
            Self::SpiWrite(e) => f.debug_tuple("SPI write").field(e).finish(),
        }
    }
}

pub struct ArduCam<
    S: spi::Write<u8> + spi::Transfer<u8>,
    I: i2c::Write + i2c::WriteRead,
    P: OutputPin,
> where
    <S as spi::Write<u8>>::Error: Debug,
    <S as spi::Transfer<u8>>::Error: Debug,
    <I as i2c::Write>::Error: Debug,
    <I as i2c::WriteRead>::Error: Debug,
    <P as OutputPin>::Error: Debug,
{
    spi: S,
    i2c: I,
    cs: P,
}

impl<S: spi::Write<u8> + spi::Transfer<u8>, I: i2c::Write + i2c::WriteRead, P: OutputPin>
    ArduCam<S, I, P>
where
    <S as spi::Write<u8>>::Error: Debug,
    <S as spi::Transfer<u8>>::Error: Debug,
    <I as i2c::Write>::Error: Debug,
    <I as i2c::WriteRead>::Error: Debug,
    <P as OutputPin>::Error: Debug,
{
    pub fn new(spi: S, i2c: I, cs: P) -> Self {
        Self { spi, i2c, cs }
    }

    pub fn i2c_write(&mut self, reg: u8, val: u8) -> Result<(), Error<S, I, P>> {
        self.i2c
            .write(SENSOR_ADDRESS, &[reg, val])
            .map_err(Error::I2cWrite)
    }

    pub fn i2c_read(&mut self, reg: u8) -> Result<u8, Error<S, I, P>> {
        let mut value = [0u8];
        self.i2c
            .write_read(SENSOR_ADDRESS, &[reg], &mut value)
            .map_err(Error::I2cRead)?;
        Ok(value[0])
    }

    fn with_cs<V, F: FnOnce(&mut S) -> Result<V, Error<S, I, P>>>(
        &mut self,
        f: F,
    ) -> Result<V, Error<S, I, P>> {
        self.cs.set_low().map_err(Error::CsLow)?;
        let v = f(&mut self.spi);
        self.cs.set_high().map_err(Error::CsHigh)?;
        v
    }

    pub fn spi_write(&mut self, buffer: &[u8]) -> Result<(), Error<S, I, P>> {
        self.with_cs(|spi| spi.write(buffer).map_err(Error::SpiWrite))
    }

    pub fn spi_write_reg(&mut self, reg: u8, val: u8) -> Result<(), Error<S, I, P>> {
        self.spi_write(&[reg | 0x80, val])
    }

    pub fn spi_read_reg(&mut self, reg: u8) -> Result<u8, Error<S, I, P>> {
        self.with_cs(|spi| {
            spi.write(&[reg]).map_err(Error::SpiWrite)?;
            Ok(spi.transfer(&mut [0u8]).map_err(Error::SpiRead)?[0])
        })
    }

    pub fn test_spi(&mut self, val: u8) -> Result<u8, Error<S, I, P>> {
        self.spi_write_reg(ArduChipRegisters::Test.into(), val)?;
        self.spi_read_reg(ArduChipRegisters::Test.into())
    }

    pub fn test_i2c(&mut self) -> Result<(u8, u8), Error<S, I, P>> {
        self.i2c_write(0xFF, 0x01)?;
        Ok((
            self.i2c_read(OV2640_CHIPID_HIGH)?,
            self.i2c_read(OV2640_CHIPID_LOW)?,
        ))
    }

    pub fn reset(&mut self, delay: &mut impl delay::DelayMs<u16>) -> Result<(), Error<S, I, P>> {
        self.spi_write_reg(0x07, 0x80)?;
        delay.delay_ms(100_u16);
        self.spi_write_reg(0x07, 0x00)?;
        delay.delay_ms(100_u16);
        Ok(())
    }

    pub fn init(&mut self, delay: &mut impl delay::DelayMs<u16>) -> Result<(), Error<S, I, P>> {
        self.i2c_write(0xFF, 0x01)?;
        self.i2c_write(0x12, 0x80)?;
        delay.delay_ms(100_u16);
        Ok(())
    }

    pub fn configure(
        &mut self,
        config: &[[u8; 2]],
        delay: &mut impl delay::DelayMs<u16>,
    ) -> Result<(), Error<S, I, P>> {
        for [reg, val] in config {
            self.i2c_write(*reg, *val)?;
        }
        delay.delay_ms(100_u16);
        Ok(())
    }

    pub fn clear_fifo(&mut self) -> Result<(), Error<S, I, P>> {
        self.spi_write_reg(ArduChipRegisters::Fifo.into(), 0x01)
    }

    pub fn read_fifo_length(&mut self) -> Result<u32, Error<S, I, P>> {
        Ok(
            ((self.spi_read_reg(ArduChipRegisters::FifoSize3.into())? as u32) << 16
                | (self.spi_read_reg(ArduChipRegisters::FifoSize2.into())? as u32) << 8
                | (self.spi_read_reg(ArduChipRegisters::FifoSize1.into())? as u32))
                & 0x7FFFFF,
        )
    }

    pub fn take_photo(
        &mut self,
        delay: &mut impl delay::DelayMs<u16>,
    ) -> Result<(), Error<S, I, P>> {
        self.clear_fifo()?;
        self.spi_write_reg(ArduChipRegisters::Fifo.into(), 0x02)?;
        while self.spi_read_reg(ArduChipRegisters::Trig.into())? & 0x08 == 0 {
            delay.delay_ms(10_u16);
        }
        Ok(())
    }

    /// Lit `length` octets de la FIFO en rafale (burst), par morceaux de `chunk.len()`
    /// octets, sans relâcher CS entre deux morceaux : `f` est appelée avec chaque morceau.
    /// Permet de traiter une image sans la garder entière en mémoire.
    pub fn burst_read_fifo_chunks(
        &mut self,
        length: usize,
        chunk: &mut [u8],
        mut f: impl FnMut(&[u8]),
    ) -> Result<(), Error<S, I, P>> {
        self.with_cs(|spi| {
            spi.write(&[ArduChipRegisters::BurstFifoRead.into()])
                .map_err(Error::SpiWrite)?;
            let mut remaining = length;
            while remaining > 0 {
                let n = remaining.min(chunk.len());
                chunk[..n].fill(0);
                f(spi.transfer(&mut chunk[..n]).map_err(Error::SpiRead)?);
                remaining -= n;
            }
            Ok(())
        })
    }

    pub fn burst_read_fifo<'a>(
        &mut self,
        buffer: &'a mut [u8],
    ) -> Result<&'a [u8], Error<S, I, P>> {
        self.with_cs(|spi| {
            spi.write(&[ArduChipRegisters::BurstFifoRead.into()])
                .map_err(Error::SpiWrite)?;
            spi.transfer(buffer).map_err(Error::SpiRead)
        })
    }
}
