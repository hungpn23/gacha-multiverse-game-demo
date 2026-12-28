use std::f32::consts::TAU;

use bevy::{light::NotShadowCaster, prelude::*};

use super::{
    components::{Coin, CoinPickup, CoinPickupMaterial},
    config::{COIN_PICKUP_DURATION, COIN_ROTATION_PERIOD},
    types::CoinPickupVisual,
};
use crate::world::resources::RowAssets;

pub(in crate::world) fn rotate_coins(time: Res<Time>, mut coins: Query<&mut Transform, With<Coin>>) {
    let rotation_radians = TAU * time.delta_secs() / COIN_ROTATION_PERIOD;

    for mut transf in &mut coins {
        transf.rotate_local_y(rotation_radians);
    }
}

pub(in crate::world) fn animate_coin_pickups(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<RowAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pickups: Query<(Entity, &mut CoinPickup)>,
    children: Query<&Children>,
    mut visuals: Query<CoinPickupVisual>,
) {
    let (graph, node) = &assets.coin.pickup_animation;

    for (coin, mut pickup) in &mut pickups {
        let previous_elapsed = pickup.elapsed;

        pickup.elapsed += time.delta_secs();
        if pickup.elapsed >= COIN_PICKUP_DURATION {
            commands.entity(coin).despawn();
            continue;
        }

        let opacity = 1.0 - pickup.elapsed / COIN_PICKUP_DURATION;

        for child in children.iter_descendants(coin) {
            let Ok((animation_player, mesh_material, is_pickup_material)) = visuals.get_mut(child) else {
                continue;
            };

            if let Some(mut animation_player) = animation_player
                && !animation_player.is_playing_animation(*node)
            {
                animation_player.play(*node).set_seek_time(previous_elapsed);
                commands.entity(child).insert(AnimationGraphHandle(graph.clone()));
            }

            if let Some(mut mesh_material) = mesh_material {
                if is_pickup_material {
                    if let Some(mut material) = materials.get_mut(&mesh_material.0) {
                        material.base_color.set_alpha(opacity);
                    }
                } else if let Some(source) = materials.get(&mesh_material.0) {
                    let mut material = source.clone();

                    material.alpha_mode = AlphaMode::Blend;
                    material.base_color.set_alpha(opacity);
                    mesh_material.0 = materials.add(material);
                    commands.entity(child).insert((CoinPickupMaterial, NotShadowCaster));
                }
            }
        }
    }
}
