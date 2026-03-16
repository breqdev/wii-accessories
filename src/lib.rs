#![no_std]
#![warn(missing_docs)]

//! A driver for [Wiimote Extension Controllers](http://wiibrew.org/wiki/Wiimote/Extension_Controllers) such as the Nunchuck and Wii Classic Controller.
//!
//! This driver supports autodetecting a range of Wiimote I2C peripherals and reporting data from the Nunchuck and Classic Controller.
//! It is designed for use on microcontrollers with I2C capability.
//! It can be used on any target that has an `embedded-hal` implementation for I2C (ESP32, STM32, etc.)
//!
//! ```rust,no_run
//! let i2c = I2c::new(peripherals.I2C0, Config::default())
//!         .unwrap()
//!         .with_sda(peripherals.GPIO5)
//!         .with_scl(peripherals.GPIO6);
//!
//! let device = WiiAccessory::new(i2c);
//!
//! println!("{:?}", device.get_input());
//! ```

mod port;
mod report;

pub use port::{AccessoryKind, WiiAccessory};
pub use report::{Joystick, WiiAccessoryReport};
