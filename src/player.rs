use std::f32::consts::FRAC_PI_2;

use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::{
        ButtonInput, Component, KeyCode, Query, Res, Single, Time, Transform, Vec3, Window, With,
    },
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::scene::ARENA_HALF_SIZE;

// Task: move_004; Subtasks: move_004_02.
// Độ nhạy: số radian xoay tương ứng với một đơn vị chuyển động chuột.
const MOUSE_SENSITIVITY: f32 = 0.002;
// Giới hạn góc nhìn dọc dưới ±90 độ một khoảng nhỏ để tránh lật góc nhìn.
const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;

// Task: jump_bounds_006; Subtasks: jump_bounds_006_02, jump_bounds_006_03.
// Camera cao 1.5 đơn vị khi chân nhân vật đứng trên sàn ở Y = 0.
pub(crate) const PLAYER_GROUND_CAMERA_HEIGHT: f32 = 1.5;
const JUMP_SPEED: f32 = 5.0;
const GRAVITY: f32 = 15.0;

// Task: move_004; Subtasks: move_004_01, move_004_02.
#[derive(Component)]
pub(crate) struct Player {
    // Góc nhìn lên/xuống hiện tại, tính bằng radian; 0 là nhìn ngang.
    pub(crate) look_pitch: f32,
    // Task: jump_bounds_006; Subtasks: jump_bounds_006_02, jump_bounds_006_03.
    // Vận tốc dọc: dương khi đi lên, âm khi rơi xuống.
    pub(crate) vertical_velocity: f32,
}

// Task: move_004; Subtasks: move_004_01, move_004_03.
pub(crate) fn move_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut players: Query<(&mut Transform, &Player)>,
) {
    // Đi 3 đơn vị mỗi giây, nên quãng đường mỗi lần cập nhật phụ thuộc thời gian đã trôi qua.
    let movement_speed = 3.0;
    let movement_distance = movement_speed * time.delta_secs();

    for (mut player_transform, _) in &mut players {
        let camera_forward = player_transform.forward();

        // Bỏ phần Y để nhìn lên/xuống không làm nhân vật bay hoặc chui xuống đất.
        // Chuẩn hóa lại để hướng đi có độ dài 1 dù góc nhìn đang ngẩng hay cúi.
        let ground_forward = Vec3::new(camera_forward.x, 0.0, camera_forward.z).normalize_or_zero();
        // Xoay hướng tiến 90 độ trên mặt đất để có hướng sang phải.
        let ground_right = Vec3::new(-ground_forward.z, 0.0, ground_forward.x);
        let mut movement_direction = Vec3::ZERO;

        if keyboard.pressed(KeyCode::KeyW) {
            movement_direction += ground_forward;
        }
        if keyboard.pressed(KeyCode::KeyS) {
            movement_direction -= ground_forward;
        }
        if keyboard.pressed(KeyCode::KeyA) {
            movement_direction -= ground_right;
        }
        if keyboard.pressed(KeyCode::KeyD) {
            movement_direction += ground_right;
        }

        // Chuẩn hóa hướng tổng hợp để đi chéo không nhanh hơn; không bấm phím thì giữ hướng bằng 0.
        player_transform.translation += movement_direction.normalize_or_zero() * movement_distance;

        // Task: jump_bounds_006; Subtasks: jump_bounds_006_01.
        keep_player_inside_arena(&mut player_transform);
    }
}

// Task: jump_bounds_006; Subtasks: jump_bounds_006_01.
fn keep_player_inside_arena(player_transform: &mut Transform) {
    // Chừa khoảng cách tới tường để camera không lọt vào bề mặt khi đi sát biên.
    let player_wall_margin = 0.2;
    let movement_limit = ARENA_HALF_SIZE - player_wall_margin;
    player_transform.translation.x = player_transform
        .translation
        .x
        .clamp(-movement_limit, movement_limit);
    player_transform.translation.z = player_transform
        .translation
        .z
        .clamp(-movement_limit, movement_limit);
}

// Task: jump_bounds_006; Subtasks: jump_bounds_006_02, jump_bounds_006_03.
pub(crate) fn update_player_jump(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut players: Query<(&mut Transform, &mut Player)>,
) {
    let delta_seconds = time.delta_secs();

    for (mut player_transform, mut player) in &mut players {
        // Chỉ bắt đầu nhảy khi đang ở sàn; giữ Space không tạo thêm lần nhảy.
        let is_on_ground = player_transform.translation.y <= PLAYER_GROUND_CAMERA_HEIGHT;
        if is_on_ground && keyboard.just_pressed(KeyCode::Space) {
            player.vertical_velocity = JUMP_SPEED;
        }

        // Trọng lực làm giảm vận tốc đi lên rồi tăng vận tốc rơi xuống.
        player.vertical_velocity -= GRAVITY * delta_seconds;
        player_transform.translation.y += player.vertical_velocity * delta_seconds;

        // Đưa camera về độ cao đứng và dừng rơi khi chạm sàn.
        if player_transform.translation.y <= PLAYER_GROUND_CAMERA_HEIGHT {
            player_transform.translation.y = PLAYER_GROUND_CAMERA_HEIGHT;
            player.vertical_velocity = 0.0;
        }
    }
}

// Task: move_004; Subtasks: move_004_02, move_004_04.
pub(crate) fn look_around(
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut players: Query<(&mut Transform, &mut Player)>,
    window: Single<(&Window, &CursorOptions), With<PrimaryWindow>>,
) {
    let (window, cursor_options) = window.into_inner();

    // Không xoay góc nhìn khi chuột đã được nhả hoặc cửa sổ mất tập trung.
    if !window.focused || cursor_options.grab_mode != CursorGrabMode::Locked {
        return;
    }

    // Tổng chuyển động chuột trong lần cập nhật này, không phải vị trí con trỏ.
    let mouse_delta = mouse_motion.delta;

    if mouse_delta.x == 0.0 && mouse_delta.y == 0.0 {
        return;
    }

    for (mut player_transform, mut player) in &mut players {
        // Chuột đi lên thường có delta Y âm, nên dấu trừ làm góc nhìn ngẩng lên.
        let desired_pitch = player.look_pitch - mouse_delta.y * MOUSE_SENSITIVITY;
        let limited_pitch = desired_pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT);
        let pitch_change = limited_pitch - player.look_pitch;

        // Quay ngang theo trục đứng của cảnh; ngẩng/cúi theo trục ngang của người chơi.
        player_transform.rotate_y(-mouse_delta.x * MOUSE_SENSITIVITY);
        player_transform.rotate_local_x(pitch_change);
        player.look_pitch = limited_pitch;
    }
}
