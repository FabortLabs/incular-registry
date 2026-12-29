use crate::ui::{drawing::drawing, fancy::gooey::gooey, motion::Looping, theme::hex};
use incular::prelude::*;
use std::{f32::consts::TAU, time::Duration};

pub fn preview() -> Widget {
    drops(10.0)
}

/// Without the effect
pub fn without() -> Widget {
    drops(0.0)
}

fn drops(strength: f32) -> Widget {
    let drops = Looping::new(Duration::from_secs(6), |phase| {
        drawing(Size::new(300.0, 180.0), [phase; 4], draw)
    })
    .still(0.1);
    if strength > 0.0 {
        gooey(strength, drops)
    } else {
        drops.into()
    }
}

fn draw([phase, ..]: &[f32; 4], canvas: &mut Canvas, size: Size) {
    let paint = Paint::new().color(hex(0x7c_3a_ed));
    let middle = Offset::new(size.width / 2.0, size.height / 2.0);
    canvas.draw_circle(middle, 36.0, &paint);
    for (rounds, start) in [(1.0, 0.0), (1.0, 0.5), (-1.0, 0.25)] {
        let angle = (phase * rounds + start) * TAU;
        let place = Offset::new(
            angle.cos().mul_add(90.0, middle.x),
            (angle * 2.0).sin().mul_add(34.0, middle.y),
        );
        canvas.draw_circle(place, 22.0, &paint);
    }
}
