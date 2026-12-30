//! The top of the window: the name, the language, the theme and the window's buttons.
//!
//! Laid out as in NoteCraft. Every part that is not a button moves the window.

use crate::app::{App, Frame, Menu, Message, Screen, Setting};
use crate::ui::{Caption, HEADER_HEIGHT};
use iced::mouse::Interaction;
use iced::widget::{column, container, image, mouse_area, opaque, row, scrollable, space, stack};
use iced::window::Direction;
use iced::{Center, Element, Fill, Length};
use lexidrift_core::theme::{Accent, ModeChoice, Theme};
use lexidrift_i18n::{AUTO, Text, Translator, id};
use std::sync::LazyLock;

/// How close to the window's edge a press resizes it.
const EDGE: f32 = 5.0;

static LOGO: LazyLock<image::Handle> = LazyLock::new(|| image::Handle::from_bytes(crate::LOGO));

/// The whole window: header, screen, the open menu, and the edges on top.
pub fn frame<'a>(app: &'a App, screen: Element<'a, Message>) -> Element<'a, Message> {
    let ui = app.ui();
    let menu = app.menu.map(|menu| {
        let list = match menu {
            Menu::Language => languages(app),
            Menu::Theme => themes(app),
        };
        let panel = container(opaque(ui.panel(list))).align_right(Fill).height(Fill).padding(8);
        // A press beside the menu closes it.
        column![space().height(HEADER_HEIGHT), opaque(mouse_area(panel).on_press(Message::Menu(menu)))]
    });
    let edges = (!app.fills_screen).then(edges);
    stack![ui.window(column![header(app), screen]), menu, edges].into()
}

fn header(app: &App) -> Element<'_, Message> {
    let ui = app.ui();
    let name = row![image(LOGO.clone()).width(26).height(26), ui.body("LexiDrift")].spacing(10);
    let handle = mouse_area(container(name.align_y(Center)).padding([0, 14]).width(Fill).center_y(Fill))
        .on_press(Message::Frame(Frame::Move))
        .on_double_click(Message::Frame(Frame::Maximize));
    let theme = Theme { mode: app.mode(), accent: app.settings.accent };
    let size = if app.fills_screen { Caption::Restore } else { Caption::Maximize };
    let caption = |kind, frame| ui.caption_button(kind, Message::Frame(frame));
    ui.header(
        row![
            handle,
            ui.language_button(
                ui.words.code(),
                app.menu == Some(Menu::Language),
                Message::Menu(Menu::Language)
            ),
            space().width(6),
            ui.theme_choice(
                ui.words.text(colour_name(theme.accent)),
                theme,
                app.menu == Some(Menu::Theme),
                Message::Menu(Menu::Theme)
            )
            .padding([5, 12]),
            space().width(6),
            ui.gear_button(matches!(app.screen, Screen::Keyboard(_) | Screen::Pad(_)), Message::OpenKeyboard),
            space().width(10),
            caption(Caption::Minimize, Frame::Minimize),
            caption(size, Frame::Maximize),
            caption(Caption::Close, Frame::Close),
        ]
        .align_y(Center),
    )
    .into()
}

/// Each language is named in itself, so it can be found from any other.
fn languages(app: &App) -> Element<'_, Message> {
    let (ui, chosen) = (app.ui(), &app.settings.language);
    let set = |code: &str| Message::Set(Setting::Language(code.to_owned()));
    let automatic = ui.words.fill(id::HOME_AUTOMATIC, &[("language", &Translator::new(AUTO).name())]);
    let automatic = ui.choice(automatic, chosen == AUTO, set(AUTO)).padding([5, 10]).width(Fill);
    let languages = Translator::for_app().map(|t| {
        ui.language_choice(t.name(), t.code(), chosen == t.code(), set(t.code())).width(Fill).into()
    });
    let list = column(std::iter::once(automatic.into()).chain(languages)).spacing(4);
    ui.section(ui.words.text(id::HOME_LANGUAGE), vec![scrollable(list).spacing(8).into()])
}

fn themes(app: &App) -> Element<'_, Message> {
    let (ui, settings) = (app.ui(), &app.settings);
    let modes = ModeChoice::ALL.map(|mode| {
        let name = match mode {
            ModeChoice::Light => id::MODE_LIGHT,
            ModeChoice::Dark => id::MODE_DARK,
            ModeChoice::System => id::HOME_SAME_AS_WINDOWS,
        };
        ui.choice(ui.words.text(name), settings.mode == mode, Message::Set(Setting::Mode(mode))).into()
    });
    let colours = Accent::ALL.map(|accent| {
        let theme = Theme { mode: app.mode(), accent };
        let set = Message::Set(Setting::Accent(accent));
        ui.theme_choice(ui.words.text(colour_name(accent)), theme, settings.accent == accent, set).into()
    });
    column![
        ui.section(ui.words.text(id::HOME_THEME), vec![row(modes).spacing(8).wrap().into()]),
        ui.section(ui.words.text(id::HOME_COLOR), vec![row(colours).spacing(8).wrap().into()]),
    ]
    .spacing(18)
    .into()
}

fn colour_name(accent: Accent) -> Text {
    match accent {
        Accent::Coral => id::COLOR_CORAL,
        Accent::Contrast => id::COLOR_CONTRAST,
        Accent::Cream => id::COLOR_CREAM,
        Accent::Purple => id::COLOR_PURPLE,
        Accent::Red => id::COLOR_RED,
        Accent::Green => id::COLOR_GREEN,
        Accent::Yellow => id::COLOR_YELLOW,
        Accent::Blue => id::COLOR_BLUE,
        Accent::Gray => id::COLOR_GRAY,
    }
}

/// Thin strips around the window that resize it.
fn edges<'a>() -> Element<'a, Message> {
    let edge = |width: Length, height: Length, side, pointer| {
        mouse_area(space().width(width).height(height))
            .on_press(Message::Frame(Frame::Resize(side)))
            .interaction(pointer)
    };
    let (thin, corner) = (Length::Fixed(EDGE), Length::Fixed(EDGE * 2.0));
    let (down, up) = (Interaction::ResizingDiagonallyDown, Interaction::ResizingDiagonallyUp);
    let (across, along) = (Interaction::ResizingHorizontally, Interaction::ResizingVertically);
    column![
        row![
            edge(corner, thin, Direction::NorthWest, down),
            edge(Fill, thin, Direction::North, along),
            edge(corner, thin, Direction::NorthEast, up),
        ],
        row![
            edge(thin, Fill, Direction::West, across),
            space().width(Fill),
            edge(thin, Fill, Direction::East, across),
        ]
        .height(Fill),
        row![
            edge(corner, thin, Direction::SouthWest, up),
            edge(Fill, thin, Direction::South, along),
            edge(corner, thin, Direction::SouthEast, down),
        ],
    ]
    .into()
}
