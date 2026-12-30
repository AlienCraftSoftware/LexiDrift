//! Colour arithmetic: mixing, and moving a colour until it can be read.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const BLACK: Self = Self(0, 0, 0);
    pub const WHITE: Self = Self(255, 255, 255);

    /// `0xrrggbb`
    pub const fn hex(value: u32) -> Self {
        Self((value >> 16) as u8, (value >> 8) as u8, value as u8)
    }

    /// `amount` of the way to `other`: 0 is this colour, 1 is the other.
    pub fn mix(self, other: Self, amount: f32) -> Self {
        let part = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round() as u8;
        Self(part(self.0, other.0), part(self.1, other.1), part(self.2, other.2))
    }

    fn luminance(self) -> f32 {
        let part = |c: u8| {
            let c = f32::from(c) / 255.0;
            if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * part(self.0) + 0.7152 * part(self.1) + 0.0722 * part(self.2)
    }

    /// Moves towards `end` until the contrast with every one of `backgrounds` is at least `least`.
    pub(super) fn readable_on(self, backgrounds: &[Self], least: f32, end: Self) -> Self {
        self.steps_to(end).find(|c| backgrounds.iter().all(|&b| contrast(*c, b) >= least)).unwrap_or(end)
    }

    /// This surface tinted by up to `most` of `tint`, but only as far as `text` can still be read on it.
    pub(super) fn tinted(self, tint: Self, most: f32, text: Self, least: f32) -> Self {
        (0..=50)
            .rev()
            .map(|step| self.mix(tint, most * step as f32 / 50.0))
            .find(|&c| contrast(text, c) >= least)
            .unwrap_or(self)
    }

    fn steps_to(self, end: Self) -> impl Iterator<Item = Self> {
        (0..=50).map(move |step| self.mix(end, step as f32 / 50.0))
    }
}

/// WCAG contrast ratio, 1 to 21.
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (a, b) = (a.luminance(), b.luminance());
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
