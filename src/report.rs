/// A report from a joystick. 0 is the center, and the full range is -127 to +127.
#[derive(Debug)]
pub struct Joystick {
    /// The X (horizontal) axis.
    pub x: i8,
    /// The Y (vertical) axis.
    pub y: i8,
}

/// A status report from a Wiimote Extension Controller.
#[derive(Debug)]
pub enum WiiAccessoryReport {
    /// A Nunchuck controller with a single analog stick.
    Nunchuck {
        /// Primary joystick of the nunchuck.
        joy: Joystick,
        /// 10-bit accelerometer data (X, Y, Z)
        accel: (u16, u16, u16),
        /// "C" (upper) button
        c: bool,
        /// "Z" (lower) button
        z: bool,
    },
    /// A Classic Controller, Classic Controller Pro, or equivalent.
    ClassicController {
        /// Left analog stick on the controller.
        left: Joystick,
        /// Right analog stick on the controller.
        right: Joystick,
        /// Left trigger on the controller (5-bit unsigned analog value).
        /// Note that the Classic Controller Pro has only a digital button,
        /// and reports either 0 or +31 for this value.
        lt: u8,
        /// Right trigger on the controller (5-bit unsigned analog value).
        /// Note that the Classic Controller Pro has only a digital button,
        /// and reports either 0 or +31 for this value.
        rt: u8,
        /// D-Pad on the controller.
        /// This library reports D-Pad inputs as "full scale", meaning
        /// each axis is either -127, 0, or +127.
        dpad: Joystick,

        /// Left shoulder button
        zl: bool,
        /// Right shoulder button
        zr: bool,
        /// "A" button
        a: bool,
        /// "B" button
        b: bool,
        /// "X" button
        x: bool,
        /// "Y" button
        y: bool,
        /// "+" or "START" button
        plus: bool,
        /// "-" or "SELECT" button
        minus: bool,
        /// Home button
        home: bool,
    },
    /// No connection to the device could be made,
    /// or the device type is unsupported
    NoConnection {},
}
