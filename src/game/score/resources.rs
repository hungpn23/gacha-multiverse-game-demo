use bevy::prelude::*;

#[derive(Default, Resource)]
pub(in crate::game) struct Score(pub(in crate::game) i32);
