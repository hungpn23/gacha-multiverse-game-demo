use bevy::{light::CascadeShadowConfigBuilder, prelude::*};

#[derive(Resource)]
pub(super) struct SceneAssets {
    pub(super) cube: Handle<Mesh>,
    pub(super) grass: [Handle<StandardMaterial>; 2],
    pub(super) road: Handle<StandardMaterial>,
    pub(super) stripe: Handle<StandardMaterial>,
    pub(super) rail_ground: Handle<StandardMaterial>,
    pub(super) rail_metal: Handle<StandardMaterial>,
    pub(super) water: Handle<StandardMaterial>,
    pub(super) coin: Handle<StandardMaterial>,
    pub(super) signal: Handle<StandardMaterial>,
    pub(super) vehicle_colors: [Handle<StandardMaterial>; 3],
    pub(super) vehicle_window: Handle<StandardMaterial>,
    pub(super) wheel: Handle<StandardMaterial>,
    pub(super) trunk: Handle<StandardMaterial>,
    pub(super) foliage: Handle<StandardMaterial>,
    pub(super) stone: Handle<StandardMaterial>,
}

pub fn apply_matte_material(
    materials: &mut Assets<StandardMaterial>,
    color: Color,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 1.0,
        reflectance: 0.1,
        ..default()
    })
}

pub(super) fn spawn_box(
    commands: &mut Commands,
    parent: Entity,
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
        ChildOf(parent),
    ));
}

pub(super) fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let assets = SceneAssets {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        grass: [
            apply_matte_material(&mut materials, Color::srgb(0.59, 0.78, 0.46)),
            apply_matte_material(&mut materials, Color::srgb(0.66, 0.83, 0.51)),
        ],
        road: apply_matte_material(&mut materials, Color::srgb(0.24, 0.29, 0.36)),
        stripe: apply_matte_material(&mut materials, Color::srgb(0.79, 0.83, 0.80)),
        rail_ground: apply_matte_material(&mut materials, Color::srgb(0.46, 0.40, 0.35)),
        rail_metal: apply_matte_material(&mut materials, Color::srgb(0.65, 0.67, 0.66)),
        water: apply_matte_material(&mut materials, Color::srgb(0.15, 0.49, 0.72)),
        coin: apply_matte_material(&mut materials, Color::srgb(1.0, 0.75, 0.05)),
        signal: apply_matte_material(&mut materials, Color::srgb(1.0, 0.03, 0.03)),
        vehicle_colors: [
            apply_matte_material(&mut materials, Color::srgb(0.80, 0.22, 0.20)),
            apply_matte_material(&mut materials, Color::srgb(0.20, 0.55, 0.80)),
            apply_matte_material(&mut materials, Color::srgb(0.76, 0.65, 0.24)),
        ],
        vehicle_window: apply_matte_material(&mut materials, Color::srgb(0.15, 0.20, 0.25)),
        wheel: apply_matte_material(&mut materials, Color::srgb(0.08, 0.08, 0.09)),
        trunk: apply_matte_material(&mut materials, Color::srgb(0.42, 0.28, 0.18)),
        foliage: apply_matte_material(&mut materials, Color::srgb(0.30, 0.57, 0.30)),
        stone: apply_matte_material(&mut materials, Color::srgb(0.55, 0.58, 0.58)),
    };

    commands.insert_resource(assets);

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
