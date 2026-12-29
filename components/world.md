# World

Where there is land, for maps made of dots.

```sh
cargo incular add world
```

- Works with incular 0.1.6

## ui/world.rs

```rust
//! Where there is land, for maps made of dots.

/// Land and sea in cells of 3 degrees: the rows run from north to south, the
/// highest bit of each is the most western cell.
///
/// Made from the map of land by Natural Earth, which is in the public domain.
const LAND: [u128; ROWS] = [
    0x00_0000_0000_0000_0000_0000_0000_0000,
    0x00_0000_0000_0000_0000_0000_0000_0000,
    0x00_0000_03fd_fff2_0000_0000_0000_0000,
    0x00_0000_5fff_fffc_00f8_0000_1a00_0000,
    0x00_000e_2587_fffc_0040_0080_1fc0_3000,
    0x00_0034_ab80_7ff8_0000_0211_fffe_0000,
    0x83_f8d7_cbf8_3ff0_001e_023f_ffff_ff86,
    0xa7_ffff_ff9e_3fc0_007f_9fff_ffff_ffff,
    0x07_ffff_ff3e_1e06_01ef_ffff_ffff_ffff,
    0x07_ffff_f83c_0c00_03df_ffff_ffff_fffe,
    0x03_83ff_f83e_0000_03cf_ffff_ffff_f040,
    0x00_00ff_ff3f_8000_21df_ffff_ffff_c0c0,
    0x00_007f_ffff_8000_77ff_ffff_ffff_f080,
    0x00_003f_fffd_4000_2fff_ffff_ffff_e000,
    0x00_003f_ffff_0000_1fff_ffff_ffff_c000,
    0x00_003f_fff8_0000_7f7c_77ff_ffff_9000,
    0x00_003f_fff0_0000_707f_fbff_fffe_0000,
    0x00_001f_ffe0_0000_7217_ffff_fff2_2000,
    0x00_000f_ffc0_0000_3f08_ffff_fff2_e000,
    0x00_0007_ff80_0000_7fff_ffff_fff8_0000,
    0x00_0007_f080_0000_ffff_f7ff_fff8_0000,
    0x00_0002_f000_0001_ffff_fbff_fff0_0000,
    0x00_0000_7000_0003_ffff_7f1f_ffe0_0000,
    0x00_0000_7228_0003_ffff_fe0f_9f80_0000,
    0x00_0000_1f00_0003_ffff_bc0e_1f08_0000,
    0x00_0000_0300_0003_ffff_f006_0780_0000,
    0x00_0000_001e_0001_ffff_f806_0100_0000,
    0x00_0000_003f_0000_ffff_f802_0404_0000,
    0x00_0000_003f_e000_73ff_f000_0e20_0000,
    0x00_0000_003f_e000_01ff_e000_0678_0000,
    0x00_0000_007f_f800_01ff_c000_06e0_8000,
    0x00_0000_007f_ff00_00ff_8000_0300_7000,
    0x00_0000_007f_ff80_00ff_8000_0140_3800,
    0x00_0000_003f_ff00_00ff_c000_0000_0400,
    0x00_0000_003f_fe00_00ff_c000_0001_d000,
    0x00_0000_001f_fe00_00ff_9800_0007_d800,
    0x00_0000_000f_fe00_00ff_1000_000f_f800,
    0x00_0000_000f_fc00_007f_3000_003f_fc00,
    0x00_0000_000f_f000_007e_0000_003f_fe00,
    0x00_0000_000f_f000_007e_0000_003f_fe00,
    0x00_0000_000f_e000_003c_0000_003f_fe00,
    0x00_0000_000f_c000_0030_0000_0018_3c00,
    0x00_0000_001f_8000_0000_0000_0000_1c02,
    0x00_0000_001e_0000_0000_0000_0000_0002,
    0x00_0000_001c_0000_0000_0000_0000_000c,
    0x00_0000_001c_0000_0000_0000_0000_0008,
    0x00_0000_0018_0000_0000_0000_0000_0000,
    0x00_0000_0018_0000_0000_0000_0000_0000,
    0x00_0000_000c_0000_0000_0000_0000_0000,
    0x00_0000_0000_0000_0000_0000_0000_0000,
    0x00_0000_0000_0000_0000_0000_0000_0000,
    0x00_0000_0000_8000_0000_0000_0000_0000,
    0x00_0000_0004_0000_0000_1fe1_ffff_f800,
    0x00_0000_000e_0000_17ff_ffef_ffff_fff0,
    0x00_0004_1fff_0001_ffff_ffff_ffff_fff8,
    0x00_bfff_fff8_003f_ffff_ffff_ffff_ffe0,
    0x00_ffff_ffe0_38ff_ffff_ffff_ffff_ffe0,
    0x00_7fff_ffff_ffff_ffff_ffff_ffff_fff0,
    0xff_ffff_ffff_ffff_ffff_ffff_ffff_ffff,
    0xff_ffff_ffff_ffff_ffff_ffff_ffff_ffff,
];
const ROWS: usize = 60;
const COLUMNS: u16 = 120;
const CELL: f32 = 3.0;

/// Whether there is land at a longitude from -180 to 180 and a latitude from
/// -90 to 90 degrees.
#[must_use]
pub fn is_land(longitude: f32, latitude: f32) -> bool {
    let column =
        (0..COLUMNS).find(|column| f32::from(*column + 1).mul_add(CELL, -180.0) > longitude);
    let row = (0_u8..)
        .zip(LAND)
        .find(|(row, _)| f32::from(*row + 1).mul_add(-CELL, 90.0) < latitude);
    match (column, row) {
        (Some(column), Some((_, row))) => row >> (COLUMNS - 1 - column) & 1 == 1,
        _ => false,
    }
}
```
