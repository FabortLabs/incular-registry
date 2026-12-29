use crate::ui::{
    assistantui::driven_screen::{Act, DrivenScreen},
    theme::Theme,
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let now = Signal::new(1);
    let next = now.clone();
    let screen = Builder::new(|context| form(&Theme::of(context)));
    let acts = [
        Act::new("Click", "Name", 0.4, 0.22),
        Act::new("Type", "Ada", 0.4, 0.48),
        Act::new("Click", "Book the berth", 0.2, 0.8),
    ];
    let screen = DrivenScreen::new("berths.example.com", screen, acts, now);
    let screen = SizedBox::new().height(260.0).child(screen);
    let tick = move || next.update(|now| *now = (*now + 1) % 3);
    every(Duration::from_secs(2), Signal::new(true), tick, screen)
}

/// What stands in for the screen.
fn form(theme: &Theme) -> Widget {
    let bar = |width: f32, height: f32, color: Color| {
        let look = BoxDecoration::new()
            .color(color)
            .border_radius(BorderRadius::circular(6.0));
        Container::new()
            .width(width)
            .height(height)
            .decoration(look)
    };
    let parts = [
        bar(90.0, 10.0, theme.border),
        bar(240.0, 30.0, theme.muted),
        bar(240.0, 30.0, theme.muted),
        bar(110.0, 30.0, theme.primary),
    ];
    let parts = Column::new(parts)
        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .cross_axis_alignment(CrossAxisAlignment::Start);
    Padding::new(EdgeInsets::all(20.0), parts).into()
}
