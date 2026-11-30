use bevy::{
    camera::Camera3d,
    ecs::system::{Commands, Query, Res, ResMut},
    prelude::{
        Assets, Color, Component, Cuboid, Mesh, Mesh3d, MeshMaterial3d, PointLight,
        StandardMaterial, Time, Transform, Vec3,
    },
};

use crate::balance::PLAYER_STARTING_HEALTH;
use crate::coin::Coin;
use crate::player::{PLAYER_GROUND_CAMERA_HEIGHT, Player, PlayerHealth};

// Tasks: jump_bounds_006, arena_layout_007; Subtasks: jump_bounds_006_01, arena_layout_007_01.
// Sàn rộng và sâu 14 đơn vị, nên tâm sàn cách mỗi mép 7 đơn vị.
pub(crate) const ARENA_HALF_SIZE: f32 = 7.0;

// Tasks: scene_005, collect_score_021; Subtasks: scene_005_04, collect_score_021_01.
#[derive(Component)]
pub(crate) struct RotatingObject;

// Task: arena_layout_007; Subtasks: arena_layout_007_02.
// Phạm vi trên mặt sàn được giữ cố định cùng vị trí của khối.
#[derive(Component)]
pub(crate) struct Obstacle {
    pub(crate) center: Vec3,
    pub(crate) half_width: f32,
}

// Task: scene_005; Subtasks: scene_005_01, scene_005_02, scene_005_03.
pub(crate) fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Sàn có tâm ở Y = -0.1 và dày 0.2, nên mặt trên nằm ở Y = 0.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(
            ARENA_HALF_SIZE * 2.0,
            0.2,
            ARENA_HALF_SIZE * 2.0,
        ))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.5, 0.3))),
        Transform::from_xyz(0.0, -0.1, 0.0),
    ));

    // Task: arena_layout_007; Subtasks: arena_layout_007_02.
    // Khối màu xanh cao 1 đơn vị, đặt tâm ở Y = 0.5 để nằm trên sàn.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.5, 0.9))),
        Transform::from_xyz(-1.5, 0.5, 0.0),
        RotatingObject,
        // Hình vuông bao ngoài khối xoay ở mọi góc; có một khoảng hở nhỏ tại một số góc.
        Obstacle {
            center: Vec3::new(-1.5, 0.5, 0.0),
            half_width: 0.71,
        },
    ));

    // Task: arena_layout_007; Subtasks: arena_layout_007_02.
    // Khối màu cam cao 2 đơn vị, đặt tâm ở Y = 1 để nằm trên sàn.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 2.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.9, 0.5, 0.3))),
        Transform::from_xyz(1.5, 1.0, 0.0),
        Obstacle {
            center: Vec3::new(1.5, 1.0, 0.0),
            half_width: 0.5,
        },
    ));

    // Task: arena_layout_007; Subtasks: arena_layout_007_01.
    spawn_arena_obstacles(&mut commands, &mut meshes, &mut materials);

    // Task: collect_score_021; Subtasks: collect_score_021_01.
    spawn_coins(&mut commands, &mut meshes, &mut materials);

    // Đặt nguồn sáng phía trên để các vật trong cảnh được chiếu sáng.
    commands.spawn((PointLight::default(), Transform::from_xyz(3.0, 8.0, 5.0)));

    // Task: jump_bounds_006; Subtasks: jump_bounds_006_01.
    spawn_arena_walls(&mut commands, &mut meshes, &mut materials);

    // Tasks: move_004, scene_005, jump_bounds_006; Subtasks: move_004_01, scene_005_02, jump_bounds_006_01, jump_bounds_006_02, jump_bounds_006_03.
    // Camera đồng thời là vị trí người chơi; bắt đầu ở trong sân, cao 1.5 đơn vị.
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, PLAYER_GROUND_CAMERA_HEIGHT, 2.0),
        Player {
            look_pitch: 0.0,
            vertical_velocity: 0.0,
        },
        // Task: player_damage_020; Subtasks: player_damage_020_01, player_damage_020_02.
        PlayerHealth {
            current: PLAYER_STARTING_HEALTH,
            seconds_until_next_hit: 0.0,
        },
    ));
}

// Task: collect_score_021; Subtasks: collect_score_021_01.
fn spawn_coins(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    // Các vị trí nằm trên lối đi, cách vật cản và điểm xuất phát của nhân vật.
    let coin_positions = [
        (-5.0, 0.0),
        (-2.5, -5.0),
        (2.5, -5.0),
        (5.0, 1.0),
        (0.0, 4.5),
    ];
    let coin_mesh = meshes.add(Cuboid::new(0.5, 0.5, 0.12));
    let coin_material = materials.add(Color::srgb(1.0, 0.8, 0.0));

    for (x, z) in coin_positions {
        commands.spawn((
            Mesh3d(coin_mesh.clone()),
            MeshMaterial3d(coin_material.clone()),
            Transform::from_xyz(x, 1.0, z),
            Coin,
            RotatingObject,
        ));
    }
}

// Task: arena_layout_007; Subtasks: arena_layout_007_01.
fn spawn_arena_obstacles(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    // Các khối đứng yên, đặt cách nhau để tạo lối đi quanh đấu trường.
    let obstacles = [
        (-4.0, -3.0),
        (0.0, -4.0),
        (4.0, -2.0),
        (-4.0, 3.0),
        (4.0, 4.0),
    ];
    let obstacle_mesh = meshes.add(Cuboid::new(1.5, 2.0, 1.5));
    let obstacle_material = materials.add(Color::srgb(0.55, 0.4, 0.3));

    for (x, z) in obstacles {
        commands.spawn((
            Mesh3d(obstacle_mesh.clone()),
            MeshMaterial3d(obstacle_material.clone()),
            Transform::from_xyz(x, 1.0, z),
            Obstacle {
                center: Vec3::new(x, 1.0, z),
                half_width: 0.75,
            },
        ));
    }
}

// Task: jump_bounds_006; Subtasks: jump_bounds_006_01.
fn spawn_arena_walls(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let wall_thickness = 0.2;
    let wall_height = 2.0;
    let wall_center = ARENA_HALF_SIZE + wall_thickness / 2.0;
    let arena_width = ARENA_HALF_SIZE * 2.0;
    let wall_material = materials.add(Color::srgb(0.5, 0.5, 0.5));

    // Mặt trong của mỗi tường trùng với mép sàn; hai tường dài phủ kín các góc.
    let walls = [
        (wall_thickness, arena_width, -wall_center, 0.0),
        (wall_thickness, arena_width, wall_center, 0.0),
        (
            arena_width + wall_thickness * 2.0,
            wall_thickness,
            0.0,
            -wall_center,
        ),
        (
            arena_width + wall_thickness * 2.0,
            wall_thickness,
            0.0,
            wall_center,
        ),
    ];

    for (width, depth, x, z) in walls {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(width, wall_height, depth))),
            MeshMaterial3d(wall_material.clone()),
            Transform::from_xyz(x, wall_height / 2.0, z),
        ));
    }
}

// Tasks: scene_005, collect_score_021; Subtasks: scene_005_04, collect_score_021_01.
pub(crate) fn rotate_objects(
    mut rotating_objects: Query<(&mut Transform, &RotatingObject)>,
    time: Res<Time>,
) {
    for (mut object_transform, _) in &mut rotating_objects {
        // Xoay 0.5 radian mỗi giây, nhân với thời gian để tốc độ không phụ thuộc số lần cập nhật.
        object_transform.rotate_y(0.5 * time.delta_secs());
    }
}
