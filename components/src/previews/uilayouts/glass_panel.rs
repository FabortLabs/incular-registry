use crate::ui::{
    theme::{Theme, hex},
    uilayouts::glass_panel::GlassPanel,
};
use incular::prelude::*;

fn scene(panel: GlassPanel) -> Widget {
    let back = LinearGradient::new(
        Offset::ZERO,
        Offset::new(420.0, 260.0),
        GradientStops::even(&[hex(0x1e_3a_8a), hex(0x7c_3a_ed), hex(0xf4_72_b6)]),
    );
    let ball = |size: f32, color: Color, left: f32, top: f32| {
        let ball = Container::new().width(size).height(size).decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(size / 2.0)),
        );
        Widget::from(Positioned::new(ball).left(left).top(top))
    };
    let back = Container::new().background(back);
    let scene = Stack::new([
        Positioned::fill(back).into(),
        ball(120.0, hex(0xfa_cc_15), 40.0, 20.0),
        ball(90.0, hex(0x22_d3_ee), 270.0, 130.0),
        Positioned::fill(Center::new(panel)).into(),
    ]);
    SizedBox::new()
        .height(240.0)
        .child(ClipRRect::new(12.0, scene))
        .into()
}

fn words(title: &str, text: &str) -> Widget {
    let words = Column::new([
        Text::new(title).style(Theme::title(Color::WHITE)),
        Text::new(text).style(Theme::text(Color::WHITE)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(4.0);
    Padding::new(EdgeInsets::all(20.0), words).into()
}

pub fn preview() -> Widget {
    scene(GlassPanel::new(words(
        "Harbour, 14 degrees",
        "Clear until the evening",
    )))
}

/// Dark glass
///
/// For a bright picture. The colour should let most light through.
pub fn dark() -> Widget {
    let words = words("New message", "Ines: the soup is on");
    scene(
        GlassPanel::new(words)
            .tint(Color::rgba(0, 0, 0, 90))
            .blur(20.0),
    )
}
