use bevy::prelude::*;

#[derive(Resource)]
pub(super) struct GrassRows {
    pub(super) next_z: i32,
    pub(super) mesh: Handle<Mesh>,
    pub(super) light_grass: Handle<StandardMaterial>,
    pub(super) dark_grass: Handle<StandardMaterial>,
}
