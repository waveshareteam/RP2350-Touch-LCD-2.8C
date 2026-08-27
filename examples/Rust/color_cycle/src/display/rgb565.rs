use embassy_rp::gpio::Output;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(u16);

impl Color {
    pub const BLACK: Self = Self(0x0000);
    pub const WHITE: Self = Self(0xFFFF);

    pub const RED: Self = Self(0xF800);
    pub const GREEN: Self = Self(0x07E0);
    pub const BLUE: Self = Self(0x001F);

    pub const YELLOW: Self = Self(0xFFE0);
    pub const CYAN: Self = Self(0x07FF);
    pub const MAGENTA: Self = Self(0xF81F);

    pub const GRAY: Self = Self(0x8410);

    pub const fn from_raw(value: u16) -> Self {
        Self(value)
    }

    pub const fn raw(self) -> u16 {
        self.0
    }
}

pub struct StaticRgb565Bus<'d> {
    pins: [Output<'d>; 16],
}

impl<'d> StaticRgb565Bus<'d> {
    pub fn new(pins: [Output<'d>; 16]) -> Self {
        Self { pins }
    }

    pub fn set_color(&mut self, color: Color) {
        let value = color.raw();

        for bit in 0..16 {
            if ((value >> bit) & 1) != 0 {
                self.pins[bit].set_high();
            } else {
                self.pins[bit].set_low();
            }
        }
    }
}