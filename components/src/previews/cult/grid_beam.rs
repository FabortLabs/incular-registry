use crate::ui::{
    cult::grid_beam::GridBeam,
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    GridBeam::new(3, 4, cells()).into()
}

/// Colors
pub fn colors() -> Widget {
    let colors = [0x000e_a5e9, 0x22_d3_ee, 0x81_8c_f8].map(hex);
    GridBeam::new(3, 4, cells()).colors(colors).into()
}

/// Twelve names of three letters.
fn cells() -> Widget {
    Builder::new(|context| {
        let style = Theme::mono(Theme::small(Theme::of(context).muted_foreground));
        let rows = [
            ["OSL", "BGO", "TRD", "SVG"],
            ["CPH", "AAR", "ARN", "GOT"],
            ["HEL", "TMP", "KEF", "DUB"],
        ];
        let rows = rows.map(|row| {
            let row = row.map(|name| {
                let name = Text::new(name).style(style.clone());
                Expanded::new(Center::new(name))
            });
            SizedBox::new().height(72.0).child(Row::new(row))
        });
        Column::new(rows).main_axis_size(MainAxisSize::Min).into()
    })
    .into()
}
