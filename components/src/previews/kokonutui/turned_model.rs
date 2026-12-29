use crate::ui::{
    kokonutui::turned_model::{ModelSpec, TurnedModel},
    theme::hex,
};
use incular::prelude::*;

/// Bowl
pub fn preview() -> Widget {
    let bowl = ModelSpec {
        height: 11.0,
        profile: vec![4.0, 6.4, 8.6, 10.4, 11.6, 12.4, 12.9, 13.2],
        ribs: 24,
        rib_depth: 0.05,
        twist: 0.12,
        glaze: hex(0x6f_9f_82),
    };
    let model = TurnedModel::new("A green bowl", bowl).ruler(true);
    SizedBox::new().height(300.0).child(model).into()
}
