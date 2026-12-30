//! The parts every screen is built from. A screen says what to show; its look is decided here.

mod buttons;
mod caption;
mod gauge;
mod gear;
mod language;
mod pad;
mod switch;
mod theme;
mod title;

pub use caption::{Caption, HEADER_HEIGHT};
pub use gauge::Gauge;
pub use theme::{colour, mode_of};

use iced::widget::{Column, Container, TextInput, column, container, row, text, text_input};
use iced::{Center, Color, Element, Fill, Font, border};
use lexidrift_core::theme::{Rgb, Theme, Tokens};
use lexidrift_i18n::Translator;

/// Verdana is wide and its b, d, p and q are not plain mirror images. Windows supplies Arabic shapes.
const READING: Font = Font::with_name("Verdana");
const BODY: f32 = 18.0;
const SMALL: f32 = 15.0;

/// Builds the parts in the colours of one theme, with words in one language.
#[derive(Clone, Copy)]
pub struct Ui {
    pub tokens: Tokens,
    pub words: Translator,
}

impl Ui {
    pub fn new(theme: Theme, words: Translator) -> Self {
        Self { tokens: theme.tokens(), words }
    }

    pub fn text<'a>(self, content: impl text::IntoFragment<'a>, size: f32, ink: Rgb) -> text::Text<'a> {
        text(content).size(size).font(READING).color(colour(ink))
    }

    pub fn body<'a>(self, content: impl text::IntoFragment<'a>) -> text::Text<'a> {
        self.ink(content, self.tokens.text)
    }

    /// Body text in another colour.
    pub fn ink<'a>(self, content: impl text::IntoFragment<'a>, ink: Rgb) -> text::Text<'a> {
        self.text(content, BODY, ink)
    }

    pub fn small<'a>(self, content: impl text::IntoFragment<'a>) -> text::Text<'a> {
        self.text(content, SMALL, self.tokens.muted)
    }

    /// A heading with its lines below.
    pub fn section<'a, M: 'a>(self, title: &'a str, lines: Vec<Element<'a, M>>) -> Element<'a, M> {
        let title = self.text(title, 24.0, self.tokens.strong);
        column![title, Column::with_children(lines).spacing(8)].spacing(8).into()
    }

    /// A name with its choices beside it.
    pub fn choices<'a, M: 'a>(self, title: &'a str, options: Vec<Element<'a, M>>) -> Element<'a, M> {
        row![self.body(title).width(120), row(options).spacing(8).wrap()].spacing(12).align_y(Center).into()
    }

    /// A line of practice text, on the side its language starts from.
    ///
    /// The container is aligned, not the text: iced 0.14 draws right-aligned Arabic text off screen.
    pub fn reading_line<'a, M: 'a>(
        self,
        content: String,
        size: f32,
        ink: Rgb,
        rtl: bool,
    ) -> Container<'a, M> {
        let line = container(self.text(content, size, ink));
        if rtl { line.align_right(Fill) } else { line.align_left(Fill) }
    }

    /// The strip along the top of the window.
    pub fn header<'a, M: 'a>(self, content: impl Into<Element<'a, M>>) -> Container<'a, M> {
        let fill = colour(self.tokens.button);
        container(content).height(HEADER_HEIGHT).width(Fill).style(move |_| filled(fill))
    }

    /// The page, with a line around it because Windows draws no frame.
    pub fn window<'a, M: 'a>(self, content: impl Into<Element<'a, M>>) -> Container<'a, M> {
        let (fill, edge) = (colour(self.tokens.page), colour(self.tokens.border));
        let line = f32::from(self.tokens.edge);
        container(content)
            .padding(line)
            .width(Fill)
            .height(Fill)
            .style(move |_| filled(fill).border(border::width(line).color(edge)))
    }

    /// A small window over the page.
    pub fn panel<'a, M: 'a>(self, content: impl Into<Element<'a, M>>) -> Container<'a, M> {
        let (fill, edge) = (colour(self.tokens.page), colour(self.tokens.border));
        let line = f32::from(self.tokens.edge);
        container(content)
            .padding(18)
            .width(400)
            .style(move |_| filled(fill).border(border::rounded(10).width(line).color(edge)))
    }

    /// A small box to type one thing in.
    pub fn input<'a, M: Clone + 'a>(
        self,
        hint: &'a str,
        value: &str,
        typed: impl Fn(String) -> M + 'a,
    ) -> TextInput<'a, M> {
        let t = self.tokens;
        text_input(hint, value).on_input(typed).font(READING).size(BODY).padding(10).style(
            move |_, status| {
                let focused = matches!(status, text_input::Status::Focused { .. });
                let (edge, line) = if focused { (t.accent, t.edge * 2) } else { (t.border, t.edge) };
                text_input::Style {
                    background: colour(t.input).into(),
                    border: border::rounded(8).width(f32::from(line)).color(colour(edge)),
                    icon: colour(t.muted),
                    placeholder: colour(t.muted),
                    value: colour(t.strong),
                    selection: colour(t.accent_soft),
                }
            },
        )
    }

    /// The box that typed text appears in.
    pub fn input_box<'a, M: 'a>(self, content: impl Into<Element<'a, M>>) -> Container<'a, M> {
        let (fill, edge) = (colour(self.tokens.input), colour(self.tokens.border));
        let line = f32::from(self.tokens.edge);
        container(content)
            .padding(20)
            .width(Fill)
            .style(move |_| filled(fill).border(border::rounded(8).width(line * 2.0).color(edge)))
    }
}

/// A plain coloured background.
pub fn filled(fill: Color) -> container::Style {
    container::Style::default().background(fill)
}
