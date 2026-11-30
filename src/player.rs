use std::f32::consts::FRAC_PI_2;

use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::{
        ButtonInput, Component, KeyCode, Query, Res, Single, Time, Transform, Vec3, Window, With,
    },
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::balance::{
    ENEMY_CONTACT_DAMAGE, ENEMY_CONTACT_DISTANCE, ENEMY_DAMAGE_INTERVAL_SECONDS, PLAYER_GRAVITY,
    PLAYER_JUMP_SPEED, PLAYER_MOVEMENT_SPEED,
};
use crate::enemy::Enemy;
use crate::scene::{ARENA_HALF_SIZE, Obstacle};

// Task: move_004; Subtasks: move_004_02.
// Độ nhạy: số radian xoay tương ứng với một đơn vị chuyển động chuột.
const MOUSE_SENSITIVITY: f32 = 0.002;
// Giới hạn góc nhìn dọc dưới ±90 độ một khoảng nhỏ để tránh lật góc nhìn.
const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;

// Tasks: jump_bounds_006, arena_layout_007; Subtasks: jump_bounds_006_01, arena_layout_007_02.
// Khoảng cách tối thiểu từ camera tới tường hoặc vật cản.
const PLAYER_COLLISION_MARGIN: f32 = 0.2;

// Task: jump_bounds_006; Subtasks: jump_bounds_006_02, jump_bounds_006_03.
// Camera cao 1.5 đơn vị khi chân nhân vật đứng trên sàn ở Y = 0.
pub(crate) const PLAYER_GROUND_CAMERA_HEIGHT: f32 = 1.5;

// Task: move_004; Subtasks: move_004_01, move_004_02.
#[derive(Component)]
pub(crate) struct Player {
    // Góc nhìn lên/xuống hiện tại, tính bằng radian; 0 là nhìn ngang.
    pub(crate) look_pitch: f32,
    // Task: jump_bounds_006; Subtasks: jump_bounds_006_02, jump_bounds_006_03.
    // Vận tốc dọc: dương khi đi lên, âm khi rơi xuống.
    pub(crate) vertical_velocity: f32,
}

// Task: player_damage_020; Subtasks: player_damage_020_01, player_damage_020_02, player_damage_020_03.
#[derive(Component)]
pub(crate) struct PlayerHealth {
    pub(crate) current: u32,
    // Thời gian còn lại trước khi có thể nhận lần sát thương tiếp theo.
    pub(crate) seconds_until_next_hit: f32,
}

// Task: player_damage_020; Subtasks: player_damage_020_02, player_damage_020_03.
pub(crate) fn apply_enemy_contact_damage(
    time: Res<Time>,
    mut players: Query<(&Transform, &mut PlayerHealth), With<Player>>,
    enemies: Query<&Transform, With<Enemy>>,
) {
    let contact_distance_squared = ENEMY_CONTACT_DISTANCE * ENEMY_CONTACT_DISTANCE;

    for (player_transform, mut health) in &mut players {
        if health.seconds_until_next_hit > 0.0 {
            health.seconds_until_next_hit -= time.delta_secs();
            if health.seconds_until_next_hit < 0.0 {
                health.seconds_until_next_hit = 0.0;
            }
        }

        // Máu bằng 0 không bị trừ tiếp; mỗi lần trúng đòn có một khoảng nghỉ chung.
        if health.current == 0 || health.seconds_until_next_hit > 0.0 {
            continue;
        }

        for enemy_transform in &enemies {
            // Cả nhân vật và kẻ địch đều di chuyển trên sàn, nên xét khoảng cách X/Z.
            let offset_x = player_transform.translation.x - enemy_transform.translation.x;
            let offset_z = player_transform.translation.z - enemy_transform.translation.z;
            let distance_squared = offset_x * offset_x + offset_z * offset_z;
            if distance_squared > contact_distance_squared {
                continue;
            }

            // Task: balance_003; Subtasks: balance_003_01.
            // Không để lượng sát thương lớn hơn số máu còn lại làm máu âm.
            if health.current > ENEMY_CONTACT_DAMAGE {
                health.current -= ENEMY_CONTACT_DAMAGE;
            } else {
                health.current = 0;
            }
            health.seconds_until_next_hit = ENEMY_DAMAGE_INTERVAL_SECONDS;
            println!("Máu nhân vật: {}", health.current);
            // Nhiều kẻ địch chạm cùng lúc vẫn chỉ gây một lần sát thương trong khoảng nghỉ.
            break;
        }
    }
}

// Task: move_004; Subtasks: move_004_01, move_004_03.
pub(crate) fn move_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut players: Query<(&mut Transform, &Player)>,
    obstacles: Query<&Obstacle>,
) {
    // Quãng đường mỗi lần cập nhật phụ thuộc tốc độ và thời gian đã trôi qua.
    let movement_distance = PLAYER_MOVEMENT_SPEED * time.delta_secs();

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
        let movement = movement_direction.normalize_or_zero() * movement_distance;
        // Task: arena_layout_007; Subtasks: arena_layout_007_02.
        move_around_obstacles(&mut player_transform, movement, &obstacles);

        // Task: jump_bounds_006; Subtasks: jump_bounds_006_01.
        keep_player_inside_arena(&mut player_transform);
    }
}

// Task: arena_layout_007; Subtasks: arena_layout_007_02.
fn move_around_obstacles(
    player_transform: &mut Transform,
    movement: Vec3,
    obstacles: &Query<&Obstacle>,
) {
    let current_x = player_transform.translation.x;
    let current_z = player_transform.translation.z;
    let mut next_x = current_x + movement.x;

    // Xử lý X trước, sau đó xử lý Z để vẫn trượt được dọc theo mặt vật cản.
    for obstacle in obstacles {
        let blocked_half_width = obstacle.half_width + PLAYER_COLLISION_MARGIN;
        let min_z = obstacle.center.z - blocked_half_width;
        let max_z = obstacle.center.z + blocked_half_width;

        if current_z > min_z && current_z < max_z {
            let min_x = obstacle.center.x - blocked_half_width;
            let max_x = obstacle.center.x + blocked_half_width;
            next_x = stop_at_obstacle(current_x, next_x, min_x, max_x);
        }
    }

    let mut next_z = current_z + movement.z;
    for obstacle in obstacles {
        let blocked_half_width = obstacle.half_width + PLAYER_COLLISION_MARGIN;
        let min_x = obstacle.center.x - blocked_half_width;
        let max_x = obstacle.center.x + blocked_half_width;

        if next_x > min_x && next_x < max_x {
            let min_z = obstacle.center.z - blocked_half_width;
            let max_z = obstacle.center.z + blocked_half_width;
            next_z = stop_at_obstacle(current_z, next_z, min_z, max_z);
        }
    }

    player_transform.translation.x = next_x;
    player_transform.translation.z = next_z;
}

// Task: arena_layout_007; Subtasks: arena_layout_007_02.
fn stop_at_obstacle(current: f32, desired: f32, min: f32, max: f32) -> f32 {
    if current <= min && desired > min {
        return min;
    }
    if current >= max && desired < max {
        return max;
    }
    desired
}

// Task: jump_bounds_006; Subtasks: jump_bounds_006_01.
fn keep_player_inside_arena(player_transform: &mut Transform) {
    let movement_limit = ARENA_HALF_SIZE - PLAYER_COLLISION_MARGIN;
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
            player.vertical_velocity = PLAYER_JUMP_SPEED;
        }

        // Trọng lực làm giảm vận tốc đi lên rồi tăng vận tốc rơi xuống.
        player.vertical_velocity -= PLAYER_GRAVITY * delta_seconds;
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
