use bevy::prelude::*;

#[derive(Component)]
pub(crate) struct Player;

#[derive(Component)]
pub(super) struct ActiveHop {
    pub(super) start_translation: Vec3,
    pub(super) landing_translation: Vec3,
    pub(super) elapsed_seconds: f32,
}
