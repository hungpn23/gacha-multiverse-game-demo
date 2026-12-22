use bevy::prelude::*;

pub(in crate::world) const ROAD_COLOR: Color = Color::srgb(0.24, 0.29, 0.36);
pub(in crate::world) const ROAD_STRIPE_COLOR: Color = Color::srgb(0.79, 0.83, 0.80);
pub(in crate::world) const TEST_ROAD_ROW: i32 = -1;

pub(in crate::world) const TEST_TRUCK_X: f32 = -15.0;
pub(in crate::world) const TEST_CAR_X: f32 = -9.0;
pub(in crate::world) const TRUCK_SIZE: Vec3 = Vec3::new(2.4, 0.9, 0.72);
pub(in crate::world) const CAR_SIZE: Vec3 = Vec3::new(1.3, 0.45, 0.72);
pub(in crate::world) const TRUCK_COLOR: Color = Color::srgb(0.80, 0.22, 0.20);
pub(in crate::world) const CAR_COLOR: Color = Color::srgb(0.20, 0.55, 0.80);

pub(in crate::world) const VEHICLE_SPEED: f32 = 4.0;
pub(in crate::world) const VEHICLE_WRAP_X: f32 = 18.0;
