use bevy::prelude::*;

use super::config::{
    STONE_COLOR, STONE_SIZE, TEST_STONE_CELL, TEST_TREE_CELL, TREE_FOLIAGE_COLOR, TREE_FOLIAGE_SIZE, TREE_TRUNK_COLOR,
    TREE_TRUNK_SIZE,
};

pub(in crate::world) fn spawn_test_stone(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Cuboid::from_size(STONE_SIZE));
    let material = materials.add(StandardMaterial::from_color(STONE_COLOR));
    let stone_y = STONE_SIZE.y / 2.0;

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_xyz(TEST_STONE_CELL.x, stone_y, TEST_STONE_CELL.y),
    ));
}

pub(in crate::world) fn spawn_test_tree(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let tree_x = TEST_TREE_CELL.x;
    let tree_z = TEST_TREE_CELL.y;

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::from_size(TREE_TRUNK_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(TREE_TRUNK_COLOR))),
        Transform::from_xyz(tree_x, TREE_TRUNK_SIZE.y / 2.0, tree_z),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::from_size(TREE_FOLIAGE_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(TREE_FOLIAGE_COLOR))),
        Transform::from_xyz(tree_x, TREE_TRUNK_SIZE.y + TREE_FOLIAGE_SIZE.y / 2.0, tree_z),
    ));
}
