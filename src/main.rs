use bevy::prelude::*;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app.add_systems(Startup, setup_scene);
    app.run();
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(8.0, 0.1, 8.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.4, 0.7, 0.4))),
        Transform::from_xyz(0.0, -0.05, 0.0),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.95, 0.8, 0.3))),
        Transform::from_xyz(0.0, 0.5, 0.0),
    ));

    commands.spawn((PointLight::default(), Transform::from_xyz(4.0, 8.0, 4.0)));

    let projection = OrthographicProjection {
        scale: 0.01,
        ..OrthographicProjection::default_3d()
    };
    let mut camera_transform = Transform::from_xyz(5.0, 7.0, 9.0);
    camera_transform.look_at(Vec3::ZERO, Vec3::Y);
    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(projection),
        camera_transform,
    ));
}
