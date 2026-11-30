use bevy::{
    picking::mesh_picking::ray_cast::{MeshRayCast, MeshRayCastSettings, RayCastVisibility},
    prelude::{
        ButtonInput, Commands, Entity, KeyCode, Message, MessageReader, MessageWriter, MouseButton,
        Query, Ray3d, Res, ResMut, Resource, Single, Time, Transform, Window, With,
    },
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{
    balance::{SHOT_DAMAGE, SHOT_INTERVAL_SECONDS, SHOT_RANGE},
    coin::{Coin, Score},
    enemy::Enemy,
    player::Player,
};

// Task: shoot_001; Subtasks: shoot_001_02, shoot_001_03, shoot_001_04.
const SHOT_FEEDBACK_SECONDS: f32 = 0.35;

// Task: shoot_001; Subtasks: shoot_001_04.
#[derive(Resource, Default)]
pub(crate) struct WeaponState {
    seconds_until_next_shot: f32,
    waiting_for_mouse_release: bool,
    pub(crate) feedback_seconds: f32,
    pub(crate) feedback_text: &'static str,
}

// Task: shoot_001; Subtasks: shoot_001_01, shoot_001_02, shoot_001_03.
#[derive(Message)]
pub(crate) struct ShotRequested;

// Task: shoot_001; Subtasks: shoot_001_02, shoot_001_03.
#[derive(Message)]
pub(crate) struct ShotHit(Entity);

// Task: shoot_001; Subtasks: shoot_001_01, shoot_001_04.
pub(crate) fn request_shots(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    window: Single<(&Window, &CursorOptions), With<PrimaryWindow>>,
    mut weapon: ResMut<WeaponState>,
    mut shots: MessageWriter<ShotRequested>,
) {
    if weapon.seconds_until_next_shot > 0.0 {
        weapon.seconds_until_next_shot -= time.delta_secs();
    }

    let (window, cursor) = window.into_inner();
    // Chỉ bắn khi cửa sổ có tiêu điểm và chuột đã khóa trước lượt xử lý khóa chuột.
    if !window.focused || cursor.grab_mode != CursorGrabMode::Locked {
        // Sau khi nhả chuột hoặc mất tiêu điểm, chờ thả nút trước khi cho bắn lại.
        weapon.waiting_for_mouse_release = true;
        return;
    }
    if weapon.waiting_for_mouse_release {
        if !mouse.pressed(MouseButton::Left) {
            weapon.waiting_for_mouse_release = false;
        }
        return;
    }
    if keyboard.just_pressed(KeyCode::Escape) || !mouse.pressed(MouseButton::Left) {
        return;
    }
    if weapon.seconds_until_next_shot > 0.0 {
        return;
    }

    weapon.seconds_until_next_shot = SHOT_INTERVAL_SECONDS;
    weapon.feedback_seconds = SHOT_FEEDBACK_SECONDS;
    weapon.feedback_text = "Shot!";
    shots.write(ShotRequested);
}

// Task: shoot_001; Subtasks: shoot_001_02.
pub(crate) fn cast_shots(
    player: Single<&Transform, With<Player>>,
    coins: Query<(), With<Coin>>,
    mut ray_cast: MeshRayCast,
    mut shots: MessageReader<ShotRequested>,
    mut shot_hits: MessageWriter<ShotHit>,
) {
    for _ in shots.read() {
        // Tia bắt đầu tại camera và đi theo tâm ngắm; coin không chặn đường bắn.
        let ray = Ray3d::new(player.translation, player.forward());
        let target_filter = |entity| !coins.contains(entity);
        let settings = MeshRayCastSettings {
            visibility: RayCastVisibility::Any,
            filter: &target_filter,
            ..Default::default()
        };
        let hits = ray_cast.cast_ray(ray, &settings);

        // Danh sách xếp gần nhất trước: chỉ xử lý vật đầu tiên trong tầm bắn.
        if hits.is_empty() {
            continue;
        }
        let (hit_entity, hit) = &hits[0];
        if hit.distance > SHOT_RANGE {
            continue;
        }
        shot_hits.write(ShotHit(*hit_entity));
    }
}

// Task: shoot_001; Subtasks: shoot_001_03, shoot_001_04.
pub(crate) fn apply_shot_hits(
    mut commands: Commands,
    mut enemies: Query<(Entity, &mut Enemy)>,
    mut shot_hits: MessageReader<ShotHit>,
    mut score: ResMut<Score>,
    mut weapon: ResMut<WeaponState>,
) {
    for hit in shot_hits.read() {
        weapon.feedback_text = "Blocked!";

        for (enemy_entity, mut enemy) in &mut enemies {
            if enemy_entity != hit.0 {
                continue;
            }
            if enemy.health == 0 {
                break;
            }

            // Task: balance_003; Subtasks: balance_003_01.
            // Giới hạn máu thấp nhất ở 0 khi sát thương lớn hơn máu còn lại.
            if enemy.health > SHOT_DAMAGE {
                enemy.health -= SHOT_DAMAGE;
            } else {
                enemy.health = 0;
            }
            weapon.feedback_text = "Hit!";
            println!("Bắn trúng kẻ địch, còn {} máu", enemy.health);

            if enemy.health == 0 {
                let mut enemy_commands = commands.entity(enemy_entity);
                enemy_commands.despawn();
                score.points += 1;
                weapon.feedback_text = "Enemy down! +1";
                println!("Hạ kẻ địch. Điểm: {}", score.points);
            }
            break;
        }
    }
}
