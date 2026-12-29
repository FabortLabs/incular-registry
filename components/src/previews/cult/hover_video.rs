use crate::ui::{
    cult::hover_video::HoverVideo,
    drawing::filling,
    theme::{Theme, hex},
    timer::every,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::time::Duration;

/// A frame of the video. Your decoder draws the real ones, for example into
/// an external texture.
fn frame(second: f32, canvas: &mut Canvas, size: Size) {
    let all = Rect::from_origin_size(Offset::ZERO, size);
    let sky = [0x0f_17_2a, 0x33_41_55].map(hex);
    let foot = Offset::new(0.0, size.height);
    let sky = LinearGradient::new(Offset::ZERO, foot, GradientStops::even(&sky));
    canvas.draw_rect(all, &Paint::new().brush(sky));
    let across = (second / 6.0).fract();
    let high = (across * std::f32::consts::PI).sin() * size.height * 0.55;
    let sun = Offset::new(across * size.width, size.height.mul_add(0.85, -high));
    canvas.draw_circle(sun, 22.0, &Paint::new().color(hex(0xfd_e6_8a)));
    let hill = Rect::from_origin_size(
        Offset::new(size.width * -0.1, size.height * 0.72),
        Size::new(size.width * 1.2, size.height * 0.8),
    );
    canvas.draw_oval(hill, &Paint::new().color(hex(0x16_65_34)));
}

pub fn preview() -> Widget {
    let (playing, second) = (Signal::new(false), Signal::new(2.0));
    let shown = second.clone();
    let video = Builder::new(move |_| {
        filling(shown.get(), |second, canvas, size| {
            frame(*second, canvas, size);
        })
    });
    let poster = Stack::new([
        Widget::from(Positioned::fill(filling((), |(), canvas, size| {
            frame(2.0, canvas, size);
        }))),
        Positioned::new(Text::new("A day in the hills").style(Theme::label(Color::WHITE)))
            .left(14.0)
            .top(12.0)
            .into(),
    ]);
    let start = second.clone();
    let player =
        HoverVideo::new("A day in the hills", poster, video, playing.clone()).on_stop(move || {
            start.set(0.0);
        });
    let player = SizedBox::new().width(360.0).height(202.0).child(player);
    let step = Duration::from_millis(100);
    every(
        step,
        playing,
        move || second.update(|at| *at += 0.1),
        player,
    )
}
