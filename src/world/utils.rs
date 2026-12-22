use bevy::prelude::*;

use crate::world::{
    config::{GRASS_DARK_GREEN, GRASS_LIGHT_GREEN},
    road::config::{ROAD_COLOR, TEST_ROAD_ROW},
};

pub(super) fn floor_color(x: i32, z: i32) -> Color {
    let mut color = if (z + x) % 2 == 0 {
        GRASS_LIGHT_GREEN
    } else {
        GRASS_DARK_GREEN
    };

    if z == TEST_ROAD_ROW {
        color = ROAD_COLOR;
    }

    color
}
