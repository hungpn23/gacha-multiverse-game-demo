use crate::player::PLAYER_SIZE;

pub(super) fn has_vehicle_collision(player_x: f32, vehicle_x: f32, vehicle_half_size_x: f32) -> bool {
    let player_half_size_x = PLAYER_SIZE.x / 2.0;

    (player_x - vehicle_x).abs() <= player_half_size_x + vehicle_half_size_x
}
