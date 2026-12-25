use crate::ui::smoothui::relay_code::RelayCode;
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your server makes the codes; here, there are only four.
    let codes = ["PIER-7Q2M", "TIDE-4X9K", "MOOR-8R3T", "KEEL-5W6H"];
    let code = Signal::new(codes[0].to_string());
    let own = code.clone();
    let renew = move || {
        let now = own.get_untracked();
        let place = codes.iter().position(|code| *code == now);
        let next = place.map_or(0, |place| (place + 1) % codes.len());
        own.set(codes[next].to_string());
    };
    RelayCode::new(code, renew).into()
}
