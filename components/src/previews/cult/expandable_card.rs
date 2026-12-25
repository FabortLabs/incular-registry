use crate::ui::{
    cult::expandable_card::ExpandableCard,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let picture = Container::new().decoration(BoxDecoration::new().gradient(LinearGradient::new(
        Offset::ZERO,
        Offset::new(320.0, 160.0),
        GradientStops::even(&[hex(0x0f_76_6e), hex(0xa3_e6_35)]),
    )));
    let card = ExpandableCard::new(
        "Hill cabin",
        "Four beds, no neighbours",
        Signal::new(false),
        || {
            Builder::new(|context| {
                let style = Theme::text(Theme::of(context).muted_foreground);
                let text = "Wood for the stove is under the stairs. The path from the road \
                            takes ten minutes, or twenty with a suitcase.";
                Text::new(text).style(style).into()
            })
            .into()
        },
    )
    .picture(picture.child(SizedBox::expand()));
    SizedBox::new().width(320.0).child(card).into()
}
