//! A keyboard key or shortcut, such as `Ctrl` `K`.

use super::theme::Theme;
use incular::{prelude::*, widgets::ExcludeSemantics};

#[derive(Clone, Debug)]
pub struct Kbd {
    keys: Vec<String>,
}

impl Kbd {
    /// One key cap per item.
    #[must_use]
    pub fn new<K: Into<String>>(keys: impl IntoIterator<Item = K>) -> Self {
        Self {
            keys: keys.into_iter().map(Into::into).collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let caps = self.keys.iter().map(|key| {
            Container::new()
                .height(20.0)
                .constraints(Constraints::new(20.0, f32::INFINITY, 0.0, f32::INFINITY))
                .padding(EdgeInsets::symmetric(5.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(4.0)),
                )
                .child(
                    Row::new([Text::new(key.clone())
                        .style(Theme::small(theme.muted_foreground))
                        .max_lines(Some(1))])
                    .main_axis_size(MainAxisSize::Min)
                    .main_axis_alignment(MainAxisAlignment::Center),
                )
        });
        Semantics::new(ExcludeSemantics::new(
            Row::new(caps)
                .main_axis_size(MainAxisSize::Min)
                .spacing(4.0),
        ))
        .label(self.keys.join(" + "))
        .into()
    }
}

impl From<Kbd> for Widget {
    fn from(value: Kbd) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
