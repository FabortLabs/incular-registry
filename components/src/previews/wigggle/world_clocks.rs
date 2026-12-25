use crate::ui::{
    now::now,
    wigggle::{
        time::Time,
        world_clocks::{Place, WorldClocks},
    },
};
use incular::prelude::*;

const HOUR: i32 = 3600;

pub fn preview() -> Widget {
    now(|now| {
        // How far their clocks are from UTC.
        let places = [("Tokyo", 9), ("Nairobi", 3), ("Lima", -5)].map(|(name, hours)| {
            let offset = hours * HOUR;
            let time = Time::from_seconds(now.unix() + i64::from(offset));
            let difference = f64::from(offset - now.offset()) / f64::from(HOUR);
            Place::new(name, time, format!("{difference:+} h"))
        });
        WorldClocks::new("World", places).into()
    })
}
