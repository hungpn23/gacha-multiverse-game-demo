use bevy::picking::mesh_picking::ray_cast::RayCastBackfaces;
use bevy::prelude::{
    Assets, Color, Commands, Component, Cuboid, Mesh, Mesh3d, MeshMaterial3d, Query, Res, ResMut,
    Resource, Single, StandardMaterial, Time, Timer, TimerMode, Transform, Vec3, With, Without,
};

use crate::player::Player;

// Task: enemy_chase_028; Subtasks: enemy_chase_028_01.
#[derive(Component)]
pub(crate) struct Enemy {
    pub(crate) health: u32,
}

// Task: enemy_chase_028; Subtasks: enemy_chase_028_04.
const ENEMY_SPAWN_INTERVAL_SECONDS: f32 = 5.0;
const MAX_ENEMIES: usize = 5;

// Task: enemy_chase_028; Subtasks: enemy_chase_028_04.
#[derive(Resource)]
pub(crate) struct EnemySpawnTimer(Timer);

// Task: enemy_chase_028; Subtasks: enemy_chase_028_01, enemy_chase_028_04.
pub(crate) fn setup_enemy_spawning(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Bắt đầu với một kẻ địch, sau đó đồng hồ tạo thêm theo chu kỳ.
    let timer = Timer::from_seconds(ENEMY_SPAWN_INTERVAL_SECONDS, TimerMode::Repeating);
    commands.insert_resource(EnemySpawnTimer(timer));
    spawn_enemy(&mut commands, &mut meshes, &mut materials);
}

// Task: enemy_chase_028; Subtasks: enemy_chase_028_04.
pub(crate) fn spawn_enemies_over_time(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut spawn_timer: ResMut<EnemySpawnTimer>,
    time: Res<Time>,
    enemies: Query<&Enemy>,
) {
    spawn_timer.0.tick(time.delta());
    if !spawn_timer.0.just_finished() {
        return;
    }

    let mut enemy_count = 0;
    for _ in &enemies {
        enemy_count += 1;
    }

    // Khi đã đủ số lượng, bỏ qua lượt này và kiểm tra lại ở chu kỳ sau.
    if enemy_count >= MAX_ENEMIES {
        return;
    }
    spawn_enemy(&mut commands, &mut meshes, &mut materials);
}

// Task: enemy_chase_028; Subtasks: enemy_chase_028_01, enemy_chase_028_04.
fn spawn_enemy(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let enemy = Enemy { health: 3 };
    println!("Kẻ địch xuất hiện với {} máu", enemy.health);

    // Task: shoot_001; Subtasks: shoot_001_02.
    // Khối cao 1.8 đơn vị nằm trên sàn; tâm ngắm ở độ cao 1.5 vẫn nằm trong khối.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.8, 1.8, 0.8))),
        MeshMaterial3d(materials.add(Color::srgb(0.9, 0.1, 0.15))),
        Transform::from_xyz(0.0, 0.9, -2.0),
        // Task: shoot_001; Subtasks: shoot_001_02.
        // Cho phép tia trúng cả mặt trong nếu camera đang nằm trong khối kẻ địch.
        RayCastBackfaces,
        enemy,
    ));
}

// Task: enemy_chase_028; Subtasks: enemy_chase_028_02, enemy_chase_028_03.
pub(crate) fn chase_player(
    player: Single<&Transform, (With<Player>, Without<Enemy>)>,
    mut enemies: Query<(&mut Transform, &Enemy)>,
    time: Res<Time>,
) {
    // Without<Enemy> loại kẻ địch khỏi tập entity đọc, tránh xung đột khi sửa Transform.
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
