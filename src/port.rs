use embedded_hal::i2c::I2c;
use log::error;

use crate::report::{Joystick, WiiAccessoryReport};

/// An I2C port used to communicate with Wiimote Extension Controllers.
pub struct WiiAccessory<I>
where
    I: I2c,
{
    i2c: I,
    kind: AccessoryKind,
}

/// The type of accessory connected to an I2C port.
#[derive(Copy, Clone, Debug)]
pub enum AccessoryKind {
    /// No device is connected to this port.
    NoConnection,
    /// The Wii Nunchuck ("Wiichuck").
    Nunchuck,
    /// Wii Classic Controller or Classic Controller Pro.
    ClassicController,
    /// Ubisoft Drawsome Graphics Tablet
    DrawsomeTablet,
    /// Guitar Hero 3 or Guitar Hero World Tour Guitar
    GuitarHeroGuitar,
    /// Guitar Hero World Tour Drums
    GuitarHeroDrums,
    /// DJ Hero Wii Turntable
    DjHeroTurntable,
    /// Taiko no Tatsujin Drum Controller
    TaTaCon,
    /// uDraw GameTablet (Graphics Tablet)
    UDrawTablet,
    /// Densha de GO! Shinkansen Controller
    ShinkansenController,
}
const WII_ACCESSORY_ADDR: u8 = 0x52;

impl<I: I2c> WiiAccessory<I> {
    /// Attempt to detect a Wii Extension Controller on the given I2C bus.
    pub fn new(mut i2c: I) -> Self {
        // Disable "encryption"
        // Write 0x55 to 0xF0, then 0x00 to 0xFB
        // http://wiibrew.org/wiki/Wiimote/Extension_Controllers#The_New_Way
        match i2c.write(WII_ACCESSORY_ADDR, &[0xF0, 0x55, 0xFB, 0x00]) {
            Ok(()) => {}
            Err(_) => {
                return Self {
                    i2c,
                    kind: AccessoryKind::NoConnection,
                };
            }
        }

        // Identify the type of controller
        i2c.write(WII_ACCESSORY_ADDR, &[0xFA]).unwrap();
        let mut identifier = [0x00; 6];
        i2c.read(WII_ACCESSORY_ADDR, &mut identifier).unwrap();

        let identifier = u64::from_be_bytes([
            0x00,
            0x00,
            identifier[0],
            identifier[1],
            identifier[2],
            identifier[3],
            identifier[4],
            identifier[5],
        ]);

        let kind = match identifier {
            0x0000_A420_0000 => AccessoryKind::Nunchuck,
            0x0000_A420_0101 => AccessoryKind::ClassicController,
            0x0100_A420_0101 => {
                // Classic Controller Pro
                AccessoryKind::ClassicController
            }
            0xFF00_A420_0013 => {
                error!("Drawsome Graphics Tablet not supported");
                AccessoryKind::NoConnection
            }
            0x0000_A420_0103 => AccessoryKind::GuitarHeroGuitar,
            0x0100_A420_0103 => AccessoryKind::GuitarHeroDrums,
            0x0300_A420_0103 => AccessoryKind::DjHeroTurntable,
            0x0000_A420_0111 => AccessoryKind::TaTaCon,
            0xFF00_A420_0112 => AccessoryKind::UDrawTablet,
            0x0000_A420_0310 => AccessoryKind::ShinkansenController,
            unknown => {
                error!("Unknown controller model: {}", unknown);
                AccessoryKind::NoConnection
            }
        };

        Self { i2c, kind }
    }

    /// Read the current status of the connected extension controller.
    pub fn get_input(&mut self) -> WiiAccessoryReport {
        match self.kind {
            AccessoryKind::Nunchuck => {
                // http://wiibrew.org/wiki/Wiimote/Extension_Controllers/Nunchuck
                self.i2c.write(WII_ACCESSORY_ADDR, &[0x00]).unwrap();
                let mut result = [0x00; 6];
                self.i2c.read(WII_ACCESSORY_ADDR, &mut result).unwrap();

                let x = (result[0x00] as i16 - 128) as i8;
                let y = (result[0x01] as i16 - 128) as i8;

                let accel_x = (result[0x02] as u16) << 2 | (result[0x05] as u16 & 0b1100) >> 2;
                let accel_y =
                    (result[0x03] as u16) << 2 | (result[0x05] as u16 & 0b110000) >> 4 as u16;
                let accel_z = (result[0x04] as u16) << 2 | (result[0x05] as u16 & 0b11000000) >> 6;

                let c = result[0x05] & 0b0010 == 0;
                let z = result[0x05] & 0b0001 == 0;

                WiiAccessoryReport::Nunchuck {
                    joy: Joystick { x, y },
                    accel: (accel_x, accel_y, accel_z),
                    c,
                    z,
                }
            }
            AccessoryKind::ClassicController => {
                // http://wiibrew.org/wiki/Wiimote/Extension_Controllers/Nunchuck
                // Assuming data format 0x01

                self.i2c.write(WII_ACCESSORY_ADDR, &[0x00]).unwrap();
                let mut result = [0x00; 6];
                self.i2c.read(WII_ACCESSORY_ADDR, &mut result).unwrap();

                let left = {
                    let x = result[0x00] & 0b111111;
                    let y = result[0x01] & 0b111111;

                    let x = (x as i16 - 32) as i8;
                    let y = (y as i16 - 32) as i8;

                    // scale from 6-bit to 8-bit values
                    let x = x << 2;
                    let y = y << 2;

                    Joystick { x, y }
                };
                let right = {
                    let x = (result[0x00] & 0b1100_0000) >> 3
                        | (result[0x01] & 0b1100_0000) >> 5
                        | (result[0x02] & 0b1000_0000) >> 7;
                    let y = result[0x02] & 0b0001_1111;

                    let x = (x as i16 - 16) as i8;
                    let y = (y as i16 - 16) as i8;

                    // scale from 5-bit to 8-bit values
                    let x = x << 3;
                    let y = y << 3;

                    Joystick { x, y }
                };

                let dpad = {
                    let l = result[0x05] & 0b0000_0010 == 0;
                    let r = result[0x04] & 0b1000_0000 == 0;
                    let u = result[0x05] & 0b0000_0010 == 0;
                    let d = result[0x04] & 0b0100_0000 == 0;

                    let x = match (l, r) {
                        (false, false) => 0,
                        (false, true) => 127,
                        (true, false) => -127,
                        (true, true) => 0,
                    };

                    let y = match (u, d) {
                        (false, false) => 0,
                        (false, true) => 127,
                        (true, false) => -127,
                        (true, true) => 0,
                    };

                    Joystick { x, y }
                };

                let lt = (result[0x02] & 0b0110_0000) >> 2 | (result[0x03] & 0b1110_0000) >> 5;
                let rt = result[0x03] & 0b0001_1111;

                WiiAccessoryReport::ClassicController {
                    left,
                    right,
                    lt,
                    rt,
                    dpad,
                    zl: result[0x05] & 0b1000_0000 == 0,
                    zr: result[0x05] & 0b0000_0100 == 0,
                    a: result[0x05] & 0b0001_0000 == 0,
                    b: result[0x05] & 0b0100_0000 == 0,
                    x: result[0x05] & 0b0000_1000 == 0,
                    y: result[0x05] & 0b0010_0000 == 0,
                    plus: result[0x04] & 0b0000_0100 == 0,
                    minus: result[0x04] & 0b0001_0000 == 0,
                    home: result[0x04] & 0b0000_1000 == 0,
                }
            }
            AccessoryKind::NoConnection => WiiAccessoryReport::NoConnection {},
            unknown => {
                error!("Device {:?} not supported", &unknown);
                WiiAccessoryReport::NoConnection {}
            }
        }
    }
}
