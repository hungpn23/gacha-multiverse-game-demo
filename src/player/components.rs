use bevy::prelude::*;

#[derive(Component)]
pub(crate) struct Player {
    pub(super) movement: Option<Movement>,
}

pub(super) struct Movement {
    pub(super) begin_translation: Vec3,
    pub(super) end_translation: Vec3,
    pub(super) elapsed_time_seconds: f32,
}
