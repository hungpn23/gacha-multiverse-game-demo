// Task: balance_003; Subtasks: balance_003_01.
// Các giá trị dưới đây quyết định nhịp chơi; thay đổi giá trị rồi chạy lại game để thử.

// Tasks: balance_003, move_004, jump_bounds_006, player_damage_020; Subtasks: balance_003_01, move_004_01, jump_bounds_006_02, jump_bounds_006_03, player_damage_020_01.
// Nhân vật: tốc độ trên sàn (đơn vị/giây), vận tốc nhảy và trọng lực.
pub(crate) const PLAYER_MOVEMENT_SPEED: f32 = 3.0;
pub(crate) const PLAYER_JUMP_SPEED: f32 = 5.0;
pub(crate) const PLAYER_GRAVITY: f32 = 15.0;
pub(crate) const PLAYER_STARTING_HEALTH: u32 = 5;

// Tasks: balance_003, enemy_chase_028; Subtasks: balance_003_01, enemy_chase_028_01, enemy_chase_028_02, enemy_chase_028_04.
// Kẻ địch: máu, tốc độ, số lượng tối đa và thời gian giữa các lần xuất hiện.
pub(crate) const ENEMY_STARTING_HEALTH: u32 = 3;
pub(crate) const ENEMY_MOVEMENT_SPEED: f32 = 1.5;
pub(crate) const MAX_ENEMIES: usize = 5;
pub(crate) const ENEMY_SPAWN_INTERVAL_SECONDS: f32 = 5.0;

// Tasks: balance_003, player_damage_020; Subtasks: balance_003_01, player_damage_020_02.
// Va chạm: khoảng cách tính trên mặt sàn, sát thương và thời gian nghỉ giữa các lần trúng.
pub(crate) const ENEMY_CONTACT_DISTANCE: f32 = 0.8;
pub(crate) const ENEMY_CONTACT_DAMAGE: u32 = 1;
pub(crate) const ENEMY_DAMAGE_INTERVAL_SECONDS: f32 = 1.0;

// Tasks: balance_003, shoot_001; Subtasks: balance_003_01, shoot_001_02, shoot_001_03, shoot_001_04.
// Súng: tầm bắn, sát thương mỗi phát và thời gian nghỉ giữa hai phát.
pub(crate) const SHOT_RANGE: f32 = 30.0;
pub(crate) const SHOT_DAMAGE: u32 = 1;
pub(crate) const SHOT_INTERVAL_SECONDS: f32 = 0.25;

// Tasks: balance_003, collect_score_021; Subtasks: balance_003_01, collect_score_021_02.
// Khoảng cách nhặt coin tính trên mặt sàn.
pub(crate) const COIN_PICKUP_RADIUS: f32 = 0.8;
