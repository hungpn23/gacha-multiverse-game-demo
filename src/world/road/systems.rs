use bevy::prelude::*;

use crate::{common::traits::EntityName, world::rail::components::Train};

use super::{
    components::Car,
    config::{
        CAR_COLOR, CAR_SIZE, CAR_SPEED, CAR_WRAP_X, TEST_CAR_X, TEST_ROAD_ROW, TEST_TRUCK_X, TRUCK_COLOR, TRUCK_SIZE,
    },
};

pub(in crate::world) fn spawn_test_cars(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cars = [
        (TEST_TRUCK_X, TRUCK_SIZE, TRUCK_COLOR),
        (TEST_CAR_X, CAR_SIZE, CAR_COLOR),
    ];

    for (x, size, color) in cars {
        commands.spawn((
            Name::new(Car::entity_name()),
            Car,
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(materials.add(StandardMaterial::from_color(color))),
            Transform::from_xyz(x, size.y / 2.0, TEST_ROAD_ROW),
        ));
    }
}

pub(in crate::world) fn move_cars(time: Res<Time>, mut transforms: Query<&mut Transform, (With<Car>, Without<Train>)>) {
    let delta_secs = time.delta_secs();

    for mut transform in &mut transforms {
        if transform.translation.x >= CAR_WRAP_X {
            transform.translation.x = -CAR_WRAP_X;
        }

        transform.translation.x += CAR_SPEED * delta_secs;
    }
}
