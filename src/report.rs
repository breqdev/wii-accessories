pub struct Joystick {
    pub x: i8,
    pub y: i8,
}

pub enum WiiAccessoryReport {
    Nunchuck {
        joy: Joystick,
        /// 10-bit accelerometer data (X, Y, Z)
        accel: (u16, u16, u16),
        /// "C" (upper) button
        c: bool,
        /// "Z" (lower) button
        z: bool,
    },
    ClassicController {
        left: Joystick,
        right: Joystick,
        lt: u8,
        rt: u8,
        dpad: Joystick,

        // Buttons
        zl: bool,
        zr: bool,
        a: bool,
        b: bool,
        x: bool,
        y: bool,
        plus: bool,
        minus: bool,
        home: bool,
    },
    NoConnection {},
}
