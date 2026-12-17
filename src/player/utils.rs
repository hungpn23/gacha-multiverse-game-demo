pub(super) fn cubic_smoothstep(progress: f32) -> f32 {
    progress.powi(2) * (3.0 - 2.0 * progress)
}

pub(super) fn parabolic_jump_height(progress: f32, peak_height_meters: f32) -> f32 {
    4.0 * peak_height_meters * progress * (1.0 - progress)
}
