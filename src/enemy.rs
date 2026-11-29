use bevy::prelude::{
    Assets, Color, Commands, Component, Cuboid, Mesh, Mesh3d, MeshMaterial3d, ResMut,
    StandardMaterial, Transform,
};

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
