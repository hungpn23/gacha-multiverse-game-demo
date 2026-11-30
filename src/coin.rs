use bevy::prelude::{
    Commands, Component, Entity, Message, MessageReader, MessageWriter, Query, ResMut, Resource,
    Single, Transform, With,
};

use crate::balance::COIN_PICKUP_RADIUS;
use crate::player::Player;

// Tasks: collect_score_021; Subtasks: collect_score_021_01, collect_score_021_02.
#[derive(Component)]
pub(crate) struct Coin;

// Task: collect_score_021; Subtasks: collect_score_021_02.
#[derive(Resource)]
pub(crate) struct Score {
    pub(crate) points: u32,
}

// Task: collect_score_021; Subtasks: collect_score_021_03.
// Mỗi thông điệp đánh dấu một coin đã được nhặt.
#[derive(Message)]
pub(crate) struct CoinCollected;

// Task: collect_score_021; Subtasks: collect_score_021_02.
pub(crate) fn collect_nearby_coins(
    mut commands: Commands,
    player: Single<&Transform, With<Player>>,
    coins: Query<(Entity, &Transform), With<Coin>>,
    mut collected_coins: MessageWriter<CoinCollected>,
) {
    // Xét khoảng cách trên mặt sàn: nhảy không làm thay đổi vùng nhặt coin.
    let pickup_radius_squared = COIN_PICKUP_RADIUS * COIN_PICKUP_RADIUS;

    for (coin_entity, coin_transform) in &coins {
        let distance_x = player.translation.x - coin_transform.translation.x;
        let distance_z = player.translation.z - coin_transform.translation.z;
        let distance_squared = distance_x * distance_x + distance_z * distance_z;
        if distance_squared > pickup_radius_squared {
            continue;
        }

        // Task: collect_score_021; Subtasks: collect_score_021_03.
        // Xếp lệnh xóa coin rồi báo để các phần khác xử lý việc nhặt.
        let mut coin_commands = commands.entity(coin_entity);
        coin_commands.despawn();
        collected_coins.write(CoinCollected);
    }
}

// Task: collect_score_021; Subtasks: collect_score_021_03.
pub(crate) fn add_points_for_collected_coins(
    mut collected_coins: MessageReader<CoinCollected>,
    mut score: ResMut<Score>,
) {
    // Mỗi thông điệp tương ứng với một điểm; hệ thống âm thanh có thể đọc riêng sau này.
    for _ in collected_coins.read() {
        score.points += 1;
        println!("Điểm: {}", score.points);
    }
}
