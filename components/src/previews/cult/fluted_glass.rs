use crate::ui::{
    cult::fluted_glass::FlutedGlass,
    drawing::filling,
    slider::{Scale, Slider},
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

fn sunset(canvas: &mut Canvas, size: Size) {
    let all = Rect::from_origin_size(Offset::ZERO, size);
    let sky = [0x1e_1b_4b, 0x7c_3a_ed, 0xfb_71_85, 0xfd_ba_74].map(hex);
    let foot = Offset::new(0.0, size.height);
    let sky = LinearGradient::new(Offset::ZERO, foot, GradientStops::even(&sky));
    canvas.draw_rect(all, &Paint::new().brush(sky));
    let sun = Offset::new(size.width * 0.5, size.height * 0.58);
    canvas.draw_circle(
        sun,
        size.height * 0.26,
        &Paint::new().color(hex(0xfe_f3_c7)),
    );
    let hill = Rect::from_origin_size(
        Offset::new(size.width * -0.2, size.height * 0.74),
        Size::new(size.width * 1.4, size.height),
    );
    canvas.draw_oval(hill, &Paint::new().color(hex(0x31_2e_81)));
}

/// Behind glass
pub fn preview() -> Widget {
    let picture = SizedBox::new()
        .width(380.0)
        .height(220.0)
        .child(FlutedGlass::new(filling((), |(), canvas, size| {
            sunset(canvas, size);
        })));
    ClipRRect::new(16.0, picture).into()
}

/// Bend
pub fn bend() -> Widget {
    let bend = Signal::new(0.5);
    let scale = Scale::new(0.0, 1.0, 0.05);
    let shown = bend.clone();
    let words = Center::new(Text::new("Reeded").style(Theme::title(Color::WHITE).font_size(64.0)));
    let behind = Stack::new([
        Widget::from(Positioned::fill(filling((), |(), canvas, size| {
            sunset(canvas, size);
        }))),
        Positioned::fill(words).into(),
    ]);
    let behind = Widget::from(behind);
    let glass = Builder::new(move |_| {
        FlutedGlass::new(behind.clone())
            .ribs(22)
            .bend(scale.fraction(shown.get()))
            .into()
    });
    let picture = SizedBox::new().width(380.0).height(180.0).child(glass);
    let slider = SizedBox::new()
        .width(240.0)
        .child(Slider::new("Bend", bend).scale(0.0, 1.0, 0.05));
    Column::new([Widget::from(ClipRRect::new(16.0, picture)), slider.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}
