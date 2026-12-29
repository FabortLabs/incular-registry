use crate::ui::{
    diceui::swap::{Swap, SwapMotion},
    icon::{Glyph, icon},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || [(); 4].map(|()| Signal::new(false)),
        |swapped, context| {
            let theme = Theme::of(context);
            let kinds = [
                ("Fade", "Done", SwapMotion::Fade, Glyph::Close, Glyph::Check),
                (
                    "Rotate",
                    "Light",
                    SwapMotion::Rotate,
                    Glyph::Moon,
                    Glyph::Sun,
                ),
                (
                    "Flip",
                    "Playing",
                    SwapMotion::Flip,
                    Glyph::Play,
                    Glyph::Pause,
                ),
                (
                    "Scale",
                    "Sound",
                    SwapMotion::Scale,
                    Glyph::VolumeOff,
                    Glyph::Volume,
                ),
            ];
            let kinds = kinds.into_iter().zip(swapped.clone());
            let kinds = kinds.map(|((name, label, motion, off, on), swapped)| {
                let swap = Swap::new(
                    label,
                    swapped,
                    move |color| icon(off, 20.0, color),
                    move |color| icon(on, 20.0, color),
                )
                .motion(motion);
                let name = Text::new(name).style(Theme::text(theme.muted_foreground));
                Column::new([Widget::from(swap), name.into()])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(10.0)
            });
            Row::new(kinds)
                .main_axis_size(MainAxisSize::Min)
                .spacing(28.0)
                .into()
        },
    )
}
