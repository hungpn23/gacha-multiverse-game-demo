use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{components::Coin, config::COIN_ROTATION_PERIOD_SECS};

pub(in crate::world) fn rotate_coins(time: Res<Time>, mut coins: Query<&mut Transform, With<Coin>>) {
    let rotation_radians = TAU * time.delta_secs() / COIN_ROTATION_PERIOD_SECS;

    for mut transf in &mut coins {
        transf.rotate_local_y(rotation_radians);
    }
}
