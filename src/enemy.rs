use bevy::prelude::{
    Assets, Color, Commands, Component, Cuboid, Mesh, Mesh3d, MeshMaterial3d, Query, Res, ResMut,
    Single, StandardMaterial, Time, Transform, Vec3, With, Without,
};

use crate::player::Player;

// Task: enemy_chase_028; Subtasks: enemy_chase_028_01.
#[derive(Component)]
pub(crate) struct Enemy {
    pub(crate) health: u32,
}

// Task: enemy_chase_028; Subtasks: enemy_chase_028_01.
pub(crate) fn spawn_enemy(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let enemy = Enemy { health: 3 };
    println!("Kẻ địch xuất hiện với {} máu", enemy.health);

    // Khối cao 1.5 đơn vị đặt trên sàn, ở lối đi phía trước nhân vật.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.8, 1.5, 0.8))),
        MeshMaterial3d(materials.add(Color::srgb(0.9, 0.1, 0.15))),
        Transform::from_xyz(0.0, 0.75, -2.0),
        enemy,
    ));
}

// Task: enemy_chase_028; Subtasks: enemy_chase_028_02, enemy_chase_028_03.
pub(crate) fn chase_player(
    player: Single<&Transform, (With<Player>, Without<Enemy>)>,
    mut enemies: Query<(&mut Transform, &Enemy)>,
    time: Res<Time>,
) {
    // Without<Enemy> đảm bảo vị trí nhân vật không trùng vị trí kẻ địch đang được sửa.
    let enemy_speed = 1.5;
    let movement_distance = enemy_speed * time.delta_secs();

    for (mut enemy_transform, _) in &mut enemies {
        // Chỉ tìm hướng trên mặt sàn để kẻ địch không bay lên khi nhân vật nhảy.
        let offset_x = player.translation.x - enemy_transform.translation.x;
        let offset_z = player.translation.z - enemy_transform.translation.z;
        let direction_to_player = Vec3::new(offset_x, 0.0, offset_z);
        let distance_squared = offset_x * offset_x + offset_z * offset_z;

        // Khi bước đi dài hơn khoảng cách còn lại, dừng đúng tại vị trí nhân vật.
        if distance_squared <= movement_distance * movement_distance {
            enemy_transform.translation.x = player.translation.x;
            enemy_transform.translation.z = player.translation.z;
            continue;
        }

        let movement_direction = direction_to_player.normalize_or_zero();
        enemy_transform.translation += movement_direction * movement_distance;
    }
}
