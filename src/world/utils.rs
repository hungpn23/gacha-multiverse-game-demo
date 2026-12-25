use bevy::prelude::*;

use crate::world::{
    config::{GRASS_DARK_GREEN, GRASS_LIGHT_GREEN},
    river::config::{RIVER_COLOR, TEST_RIVER_ROW},
    road::config::{ROAD_COLOR, TEST_ROAD_ROW},
};

pub(crate) fn is_test_river_row(row: f32) -> bool {
    row == TEST_RIVER_ROW || row == TEST_RIVER_ROW - 1.0
}

pub(super) fn floor_color(x: f32, z: f32) -> Color {
    let mut color = if (z + x) % 2.0 == 0.0 {
        GRASS_LIGHT_GREEN
    } else {
        GRASS_DARK_GREEN
    };

    if z == TEST_ROAD_ROW {
        color = ROAD_COLOR;
    }

    if is_test_river_row(z) {
        color = RIVER_COLOR
    }

    color
}
