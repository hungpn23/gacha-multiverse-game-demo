use bevy::prelude::*;

#[derive(Default, Resource)]
pub(in crate::game) struct CoinCount(pub(in crate::game) u32);

impl CoinCount {
    pub(in crate::game) fn reset(mut count: ResMut<Self>) {
        *count = Self::default();
    }

    pub(super) fn increase(&mut self) {
        self.0 += 1;
    }
}
