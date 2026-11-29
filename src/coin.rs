use bevy::prelude::{
    Commands, Component, Entity, Query, ResMut, Resource, Single, Transform, With,
};

use crate::player::Player;

// Tasks: collect_score_021; Subtasks: collect_score_021_01, collect_score_021_02.
#[derive(Component)]
pub(crate) struct Coin;

// Task: collect_score_021; Subtasks: collect_score_021_02.
#[derive(Resource)]
pub(crate) struct Score {
    pub(crate) points: u32,
}

// Task: collect_score_021; Subtasks: collect_score_021_02.
pub(crate) fn collect_nearby_coins(
    mut commands: Commands,
    player: Single<&Transform, With<Player>>,
    coins: Query<(Entity, &Transform), With<Coin>>,
    mut score: ResMut<Score>,
) {
    // Xét khoảng cách trên mặt sàn: nhảy không làm thay đổi vùng nhặt coin.
    let pickup_radius = 0.8;
    let pickup_radius_squared = pickup_radius * pickup_radius;

    for (coin_entity, coin_transform) in &coins {
        let distance_x = player.translation.x - coin_transform.translation.x;
        let distance_z = player.translation.z - coin_transform.translation.z;
        let distance_squared = distance_x * distance_x + distance_z * distance_z;
        if distance_squared > pickup_radius_squared {
            continue;
        }

        // Xếp lệnh xóa coin và cộng một điểm cho mỗi coin được nhặt.
        let mut coin_commands = commands.entity(coin_entity);
        coin_commands.despawn();
        score.points += 1;
        println!("Điểm: {}", score.points);
    }
}
