//! From a theme to the colour of each part of the screen.

use super::{Accent, Mode, Rgb, Theme};

/// WCAG contrast for the text people read most.
const TEXT: f32 = 7.0;
const SMALL_TEXT: f32 = 4.5;
/// Edges and other things that are not text.
const SHAPE: f32 = 3.0;
/// For small text and colours in the high contrast theme.
const HIGH: f32 = 7.0;
/// Only black on white, or white on black.
const HIGHEST: f32 = 20.9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tokens {
    pub page: Rgb,
    /// Where typed text appears.
    pub input: Rgb,
    pub button: Rgb,
    pub button_hover: Rgb,
    pub border: Rgb,
    /// How thick edges are, in pixels. Whatever is chosen has twice this.
    pub edge: u8,
    pub text: Rgb,
    pub muted: Rgb,
    /// Headings and typed text.
    pub strong: Rgb,
    /// The main button, and the edge of whatever is chosen.
    pub accent: Rgb,
    pub accent_hover: Rgb,
    pub on_accent: Rgb,
    /// Behind whatever is chosen. Text on it is in the `text` colour.
    pub accent_soft: Rgb,
    pub good: Rgb,
    pub warn: Rgb,
    pub bad: Rgb,
    /// The keyboard key with the most mistakes. Calm keys have the `button` colour.
    pub hot_key: Rgb,
}

/// The starting colours, before the contrast checks.
struct Base {
    page: Rgb,
    input: Rgb,
    button: Rgb,
    text: Rgb,
    muted: Rgb,
    accent: Rgb,
}

impl Base {
    fn of(Theme { mode, accent }: Theme) -> Self {
        let dark = mode == Mode::Dark;
        let pick = |light, dark_one| Rgb::hex(if dark { dark_one } else { light });
        let colour = match accent {
            Accent::Coral => pick(0xb83b1e, 0xff886b),
            Accent::Contrast => pick(0x00007a, 0xffff00),
            Accent::Cream => pick(0x1f5f8b, 0x8cc4e8),
            Accent::Purple => pick(0x7a45b8, 0xb085e8),
            Accent::Red => pick(0xc0392b, 0xff8a80),
            Accent::Green => pick(0x1e8a44, 0x6cd08a),
            Accent::Yellow => pick(0xa87400, 0xf2c94c),
            Accent::Blue => pick(0x1a5fd0, 0x8fb8ff),
            Accent::Gray => pick(0x5b6472, 0xb4bcc8),
        };
        if accent == Accent::Contrast {
            let (back, front) = (pick(0xffffff, 0x000000), pick(0x000000, 0xffffff));
            return Self { page: back, input: back, button: back, text: front, muted: front, accent: colour };
        }
        if accent == Accent::Coral {
            return Self {
                page: pick(0xf7f3ec, 0x141312),
                input: pick(0xfffdf9, 0x1a1817),
                button: pick(0xefe9df, 0x1e1c1a),
                text: pick(0x1e1b18, 0xefeae2),
                muted: pick(0x6b625a, 0xa89f95),
                accent: colour,
            };
        }
        if accent == Accent::Cream {
            return Self {
                page: pick(0xfaf4e6, 0x26221b),
                input: pick(0xfffcf3, 0x1d1a15),
                button: pick(0xebe1c8, 0x383227),
                text: pick(0x2b2a33, 0xf3ead6),
                muted: pick(0x6b665c, 0xb8ad98),
                accent: colour,
            };
        }
        // Purple and gray keep neutral surfaces.
        let tint = match accent {
            Accent::Purple | Accent::Gray => 0.0,
            _ if dark => 0.10,
            _ => 0.05,
        };
        Self {
            page: pick(0xf7f7f9, 0x1b1922).mix(colour, tint),
            input: pick(0xffffff, 0x14121a).mix(colour, tint / 2.0),
            button: pick(0xeeeef3, 0x262330).mix(colour, tint),
            text: pick(0x1e1a2b, 0xece8f5),
            muted: pick(0x5f5875, 0xa59dbb),
            accent: colour,
        }
    }
}

impl Tokens {
    pub(super) fn new(theme: Theme) -> Self {
        let Base { page, input, button, text, muted, accent } = Base::of(theme);
        let dark = theme.mode == Mode::Dark;
        let end = if dark { Rgb::WHITE } else { Rgb::BLACK };
        let high = theme.accent == Accent::Contrast;
        let (small, shape) = if high { (HIGH, HIGHEST) } else { (SMALL_TEXT, SHAPE) };
        let status = |light, dark_one| {
            Rgb::hex(if dark { dark_one } else { light }).readable_on(&[page, button], small, end)
        };
        // Coral is the exact brand colour. That is enough for a button, but not for reading, so there the
        // headings and typed text are in ink.
        let (accent, strong, on_accent, accent_soft) = if theme.accent == Accent::Coral {
            let pick = |light, dark_one| Rgb::hex(if dark { dark_one } else { light });
            (accent, text, pick(0xfffdf9, 0x19110e), pick(0xf7ddd5, 0x3a211b))
        } else {
            let accent = accent.readable_on(&[page, input], TEXT, end);
            (accent, accent, page, button.tinted(accent, 0.3, text, TEXT))
        };
        let bad = status(0xb3372f, 0xff8a80);
        Self {
            page,
            input,
            button,
            button_hover: button.tinted(accent, 0.18, text, TEXT),
            border: page.readable_on(&[page, input, button], shape, text),
            edge: if high { 2 } else { 1 },
            text,
            muted: muted.readable_on(&[page], SMALL_TEXT, end),
            strong,
            accent,
            accent_hover: accent.mix(end, 0.2),
            on_accent,
            accent_soft,
            good: status(0x2e7d4f, 0x6cd08a),
            warn: status(0xb26a00, 0xf2c94c),
            bad,
            hot_key: button.tinted(bad, 0.7, text, small),
        }
    }
}
