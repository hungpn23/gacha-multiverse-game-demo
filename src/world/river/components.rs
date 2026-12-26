use bevy::prelude::*;

use crate::common::traits::EntityName;

#[derive(Component)]
pub(crate) struct Log {
    pub(crate) speed: f32,
}

impl EntityName for Log {
    fn entity_name() -> &'static str {
        "Log"
    }
}
