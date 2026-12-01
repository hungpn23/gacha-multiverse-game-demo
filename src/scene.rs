use bevy::{light::CascadeShadowConfigBuilder, prelude::*};

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.75, 0.86, 0.91)));
        app.insert_resource(GlobalAmbientLight {
            brightness: 250.0,
            ..default()
        });
        app.add_systems(Startup, setup_scene);
    }
}

fn matte_material(
    materials: &mut Assets<StandardMaterial>,
    color: Color,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 1.0,
        metallic: 0.0,
        reflectance: 0.1,
        ..default()
    })
}

fn spawn_box(
    commands: &mut Commands,
    mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    position: Vec3,
    size: Vec3,
) {
    let mut transform = Transform::from_translation(position);
    transform.scale = size;
    commands.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(material.clone()),
        transform,
    ));
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let grass = matte_material(&mut materials, Color::srgb(0.59, 0.78, 0.46));
    let grass_alt = matte_material(&mut materials, Color::srgb(0.66, 0.83, 0.51));
    let road = matte_material(&mut materials, Color::srgb(0.24, 0.29, 0.36));
    let stripe = matte_material(&mut materials, Color::srgb(0.79, 0.83, 0.80));
    let trunk = matte_material(&mut materials, Color::srgb(0.42, 0.28, 0.18));
    let foliage = matte_material(&mut materials, Color::srgb(0.30, 0.57, 0.30));
    let marker = matte_material(&mut materials, Color::srgb(0.95, 0.80, 0.30));

    for row in -8..=3 {
        let material = match row {
            -4..=-2 => &road,
            _ if row % 2 == 0 => &grass,
            _ => &grass_alt,
        };
        spawn_box(
            &mut commands,
            &cube,
            material,
            Vec3::new(0.0, -0.05, row as f32),
            Vec3::new(14.0, 0.1, 1.0),
        );
    }

    for row in [-4.0, -3.0, -2.0] {
        for column in -3..=3 {
            spawn_box(
                &mut commands,
                &cube,
                &stripe,
                Vec3::new(column as f32 * 2.0, 0.01, row + 0.43),
                Vec3::new(0.9, 0.02, 0.06),
            );
        }
    }

    for (x, z) in [(-3.0, 0.0), (3.0, -1.0), (-3.0, -6.0), (3.0, -7.0)] {
        spawn_box(
            &mut commands,
            &cube,
            &trunk,
            Vec3::new(x, 0.35, z),
            Vec3::new(0.3, 0.7, 0.3),
        );
        spawn_box(
            &mut commands,
            &cube,
            &foliage,
            Vec3::new(x, 1.0, z),
            Vec3::new(0.9, 0.8, 0.9),
        );
    }

    spawn_box(
        &mut commands,
        &cube,
        &marker,
        Vec3::new(0.0, 0.5, 0.0),
        Vec3::ONE,
    );

    let mut light_transform = Transform::from_xyz(4.0, 8.0, 4.0);
    light_transform.look_at(Vec3::ZERO, Vec3::Y);
    let shadow_config = CascadeShadowConfigBuilder {
        num_cascades: 1,
        minimum_distance: 25.0,
        maximum_distance: 60.0,
        ..default()
    };
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        light_transform,
        shadow_config.build(),
    ));
}
