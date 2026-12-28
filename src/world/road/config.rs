use bevy::prelude::*;

pub(super) const ROAD_VEHICLE_WRAP_X: f32 = 18.0;
pub(super) const BASE_VEHICLE_COUNT: i32 = 6;
pub(super) const EXTRA_VEHICLE_COUNT: f32 = 2.0;
pub(super) const MIN_SPEED: f32 = 1.5;
pub(super) const MAX_SPEED: f32 = 3.0;
pub(super) const DIFFICULTY_SPEED_FACTOR: f32 = 0.8;
pub(super) const DIFFICULTY_RAMP_ROWS: f32 = 80.0;
pub(super) const CAR_SIZE: Vec3 = Vec3::new(1.3, 0.45, 0.72);
pub(super) const TRUCK_SIZE: Vec3 = Vec3::new(2.4, 0.9, 0.72);
pub(super) const CAR_MODEL_PATH: &str = "models/voxel_car.glb";
pub(super) const TRUCK_MODEL_PATH: &str = "models/voxel_truck.glb";
pub(super) const ROAD_COLOR: Color = Color::srgb_u8(0x34, 0x3C, 0x4C);
pub(super) const ROAD_STRIPE_COLOR: Color = Color::srgb_u8(0xE4, 0xE9, 0xEF);
pub(super) const ROAD_STRIPE_SIZE: Vec3 = Vec3::new(0.9, 0.02, 0.06);
pub(super) const HORN_DISTANCE: f32 = 4.0;
pub(super) const HORN_CHANCE: f64 = 0.2;
