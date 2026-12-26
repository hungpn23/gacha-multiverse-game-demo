use bevy::prelude::*;

#[derive(Component)]
pub(crate) struct Coin {
    pub(crate) cell: IVec2,
}
