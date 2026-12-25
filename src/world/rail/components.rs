use bevy::prelude::*;

use crate::common::traits::EntityName;

#[derive(Component)]
pub(crate) struct Train {
    pub(super) cycle_elapsed_secs: f32,
    pub(super) rail_material: Handle<StandardMaterial>,
}

impl EntityName for Train {
    fn entity_name() -> &'static str {
        "Train"
    }
}
