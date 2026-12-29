use crate::ui::bklit::{
    map_stat::MapStat,
    region_map::{Region, RegionMap},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let north = vec![
        [172.7, -34.4],
        [174.6, -36.2],
        [176.2, -37.6],
        [178.5, -37.7],
        [177.9, -39.2],
        [176.9, -39.5],
        [175.3, -41.6],
        [174.6, -41.2],
        [175.1, -40.2],
        [173.8, -39.3],
        [174.8, -38.2],
        [174.6, -36.9],
    ];
    let south = vec![
        [172.7, -40.5],
        [174.3, -41.2],
        [172.8, -43.3],
        [173.0, -43.8],
        [171.3, -44.3],
        [170.6, -45.8],
        [168.8, -46.6],
        [166.6, -46.0],
        [168.3, -44.1],
        [170.5, -43.0],
        [171.9, -41.6],
    ];
    let islands = [
        Region::new("North Island", 9_420.0, [north]),
        Region::new("South Island", 3_185.0, [south]),
    ];
    let map = RegionMap::new("Visitors by island", islands);
    let card = MapStat::new("Visitors", "12,605", map).change(8.2);
    SizedBox::new().width(300.0).child(card).into()
}
