use crate::ui::{
    icons::lucide,
    magicui::animated_beam::{AnimatedBeam, Beam},
    theme::Theme,
    vector::{Vector, vector},
};
use incular::prelude::*;

fn thing(icon: Vector) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Container::new()
            .width(48.0)
            .height(48.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(24.0)),
            )
            .child(vector(icon, 20.0, theme.foreground))
            .into()
    })
    .into()
}

pub fn preview() -> Widget {
    AnimatedBeam::new(
        [
            (Alignment::new(-0.8, -0.7), thing(lucide::FILE)),
            (Alignment::new(-0.8, 0.0), thing(lucide::MAP)),
            (Alignment::new(-0.8, 0.7), thing(lucide::CHART_LINE)),
            (Alignment::new(0.0, 0.0), thing(lucide::BOT)),
            (Alignment::new(0.8, 0.0), thing(lucide::USERS)),
        ],
        [
            Beam::new(0, 3).curve(30.0),
            Beam::new(1, 3).delay(0.2),
            Beam::new(2, 3).curve(-30.0).delay(0.4),
            Beam::new(3, 4).delay(0.6),
        ],
    )
    .into()
}

/// There and back
pub fn both_ways() -> Widget {
    AnimatedBeam::new(
        [
            (Alignment::new(-0.7, 0.0), thing(lucide::USERS)),
            (Alignment::new(0.7, 0.0), thing(lucide::BOT)),
        ],
        [
            Beam::new(0, 1).curve(28.0),
            Beam::new(1, 0).curve(-28.0).delay(0.5),
        ],
    )
    .into()
}
