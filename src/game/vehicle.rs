use bevy::camera::primitives::Aabb;

pub(super) fn is_colliding(delta_x_to_player: f32, vehicle_bounds: &Aabb) -> bool {
    delta_x_to_player.abs() <= vehicle_bounds.half_extents.x
}
