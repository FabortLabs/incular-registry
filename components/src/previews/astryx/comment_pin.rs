use crate::ui::{astryx::comment_pin::CommentPin, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(None);
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let pin = |index: usize| {
            let (open, now) = (open.clone(), open.get());
            let press = move || {
                open.set((now != Some(index)).then_some(index));
            };
            let pin = match index {
                0 => CommentPin::new("About the roof", ["Ines Marsh"], press).unread(true),
                1 => CommentPin::new("About the door", ["Tom Reed", "Ada Holt"], press).threads(2),
                _ => {
                    let people = ["Ada Holt", "Ines Marsh", "Tom Reed", "Bo Lind"];
                    CommentPin::new("About the garden", people, press).threads(7)
                }
            };
            pin.current(now == Some(index))
        };
        let plan = Container::new().width(420.0).height(220.0).decoration(
            BoxDecoration::new()
                .color(theme.muted)
                .border_radius(BorderRadius::circular(theme.radius)),
        );
        let at = |index, left, top| {
            let pin = Positioned::new(pin(index)).left(left).top(top);
            Widget::from(pin)
        };
        Stack::new([
            plan.into(),
            at(0, 60.0, 40.0),
            at(1, 230.0, 84.0),
            at(2, 110.0, 150.0),
        ])
        .into()
    })
    .into()
}
