//! A box to type several lines in, where the caller decides what some keys do.

use super::{READING, Ui, colour};
use iced::widget::text_editor;
use iced::widget::text_editor::{self as editor, Action, Binding, Content, KeyPress, Status};
use iced::{Element, border};

impl Ui {
    /// `on_key` is asked first about every key pressed here. `None` lets the box do as always.
    pub fn text_box<'a, M: Clone + 'a>(
        self,
        id: &'static str,
        hint: &'a str,
        content: &'a Content,
        edit: impl Fn(Action) -> M + 'a,
        on_key: impl Fn(&KeyPress) -> Option<M> + 'a,
    ) -> Element<'a, M> {
        let t = self.tokens;
        text_editor(content)
            .id(id)
            .placeholder(hint)
            .on_action(edit)
            .font(READING)
            .size(24)
            .padding(16)
            .height(120)
            .key_binding(move |press| {
                let ours = matches!(press.status, Status::Focused { .. }).then(|| on_key(&press)).flatten();
                ours.map(Binding::Custom).or_else(|| Binding::from_key_press(press))
            })
            .style(move |_, status| {
                let focused = matches!(status, Status::Focused { .. });
                let (edge, line) = if focused { (t.accent, t.edge * 2) } else { (t.border, t.edge) };
                editor::Style {
                    background: colour(t.input).into(),
                    border: border::rounded(8).width(f32::from(line)).color(colour(edge)),
                    placeholder: colour(t.muted),
                    value: colour(t.strong),
                    selection: colour(t.accent_soft),
                }
            })
            .into()
    }
}
