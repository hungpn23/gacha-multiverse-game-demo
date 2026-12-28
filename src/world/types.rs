use std::ops::RangeInclusive;

use bevy::prelude::*;

use super::{
    components::RowKind,
    config::{GRASS_DARK_GREEN, GRASS_LIGHT_GREEN},
};

pub(super) struct RowLayout {
    pub(super) z: i32,
    pub(super) kind: RowKind,
    pub(super) path_columns: Option<RangeInclusive<i32>>,
}

pub(super) struct GrassAssets {
    light: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
}

impl GrassAssets {
    pub(super) fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            light: materials.add(StandardMaterial::from_color(GRASS_LIGHT_GREEN)),
            dark: materials.add(StandardMaterial::from_color(GRASS_DARK_GREEN)),
        }
    }

    pub(super) fn material_at(&self, z: i32) -> &Handle<StandardMaterial> {
        if z % 2 == 0 { &self.dark } else { &self.light }
    }
}
