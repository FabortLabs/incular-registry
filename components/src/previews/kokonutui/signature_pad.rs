use crate::ui::kokonutui::signature_pad::SignaturePad;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(|| Signal::new(Vec::new()), |strokes, _| pad(strokes))
}

/// Signed
pub fn signed() -> Widget {
    Widget::with_mounted_value(
        || {
            let wave = [
                (60.0, 90.0),
                (80.0, 40.0),
                (95.0, 60.0),
                (85.0, 110.0),
                (110.0, 85.0),
                (130.0, 70.0),
                (135.0, 100.0),
                (160.0, 80.0),
                (180.0, 100.0),
                (210.0, 75.0),
                (260.0, 85.0),
            ];
            Signal::new(vec![wave.map(|(x, y)| Offset::new(x, y)).to_vec()])
        },
        |strokes, _| pad(strokes),
    )
}

fn pad(strokes: &Signal<Vec<Vec<Offset>>>) -> Widget {
    SizedBox::new()
        .width(360.0)
        .child(SignaturePad::new("Your signature", strokes.clone()))
        .into()
}
