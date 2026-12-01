---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/game.rs"
  - "src/player.rs"
  - "src/scene.rs"
  - ".context/Board/18 - Menu, màn kết thúc và chơi lại.md"
verified_at: 2026-12-01
---

# 18 - Menu, màn kết thúc và chơi lại

Thẻ gốc: [[Board/18 - Menu, màn kết thúc và chơi lại|18 - Menu, màn kết thúc và chơi lại]].

Mục tiêu: theo dõi một lượt hoàn chỉnh từ mở game, bắt đầu, thua đến chơi lại. State mô tả giai đoạn chơi; yêu cầu chuyển state và các system chạy lúc vào/rời state là những việc riêng.

## Đọc code theo từng đoạn

### Imports, các trạng thái và đăng ký

Nguồn: `src/game.rs`, dòng 1–56.

```rust
   1 | use std::{fs, io::ErrorKind};
   2 |
   3 | use bevy::{
   4 |     camera::CameraUpdateSystems,
   5 |     prelude::*,
   6 |     transform::TransformSystems,
   7 |     ui_widgets::{Activate, Button, observe},
   8 | };
   9 |
  10 | use crate::player::{Player, move_player};
  11 |
  12 | pub struct GamePlugin;
  13 |
  14 | const HIGH_SCORE_FILE: &str = "highscore.txt";
  15 | const HIGH_SCORE_TEMP_FILE: &str = "highscore.tmp";
  16 |
  17 | #[derive(Default, Resource)]
  18 | struct Score(i32);
  19 |
  20 | #[derive(Component)]
  21 | struct ScoreLabel;
  22 |
  23 | #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, States)]
  24 | pub(crate) enum GameState {
  25 |     #[default]
  26 |     Menu,
  27 |     Playing,
  28 |     GameOver,
  29 | }
  30 |
  31 | impl Plugin for GamePlugin {
  32 |     fn build(&self, app: &mut App) {
  33 |         app.init_state::<GameState>();
  34 |         app.init_resource::<Score>();
  35 |         app.add_systems(Startup, show_score);
  36 |         app.add_systems(OnEnter(GameState::Menu), show_menu);
  37 |         app.add_systems(
  38 |             Update,
  39 |             start_with_keyboard.run_if(in_state(GameState::Menu)),
  40 |         );
  41 |         app.add_systems(OnEnter(GameState::Playing), show_score_hud);
  42 |         app.add_systems(OnExit(GameState::Playing), hide_score_hud);
  43 |
  44 |         let update_score = update_score.after(move_player);
  45 |
  46 |         app.add_systems(Update, update_score.run_if(in_state(GameState::Playing)));
  47 |         app.add_systems(OnEnter(GameState::GameOver), show_game_over);
  48 |         app.add_systems(OnExit(GameState::GameOver), reset_score);
  49 |         app.add_systems(Update, restart.run_if(in_state(GameState::GameOver)));
  50 |
  51 |         let check = check_left_behind.after(TransformSystems::Propagate);
  52 |         let check = check.after(CameraUpdateSystems);
  53 |
  54 |         app.add_systems(PostUpdate, check.run_if(in_state(GameState::Playing)));
  55 |     }
  56 | }
```

Dòng 1 nhập thao tác file và loại lỗi dùng cho kỷ lục; 3–8 nhập các kiểu Bevy, cập nhật camera/transform, và widget nút. 10 nhập Player và system di chuyển. 12–21 định nghĩa plugin, tên file và dữ liệu điểm; xem task 12 và 19. 23–29: enum có ba biến thể `Menu`, `Playing`, `GameOver`; `#[default]` chọn Menu ban đầu. `#[derive(...)]` sinh các trait cần để Bevy dùng enum làm state; `Clone`/`Copy` cho phép sao chép giá trị nhỏ, `Eq`/`PartialEq` so sánh, `Hash` hỗ trợ cơ chế tra cứu, `Debug` hỗ trợ hiển thị debug. Xem [[Knowledge/Rust/Enum|enum]], [[Knowledge/Rust/derive|derive]], [[Knowledge/Rust/Trait|trait]].

Dòng 31–56: `init_state` khởi tạo state, `init_resource` tạo điểm, Startup tạo HUD. `OnEnter(Menu)` dựng menu, Update khi Menu nhận Enter; `OnEnter(Playing)` hiện HUD và `OnExit(Playing)` ẩn HUD. Sau di chuyển cập nhật điểm. `OnEnter(GameOver)` dựng màn kết thúc và lưu điểm; `OnExit(GameOver)` đặt lại điểm; trong GameOver nhận phím restart. Cuối cùng đăng ký kiểm tra bỏ lại ở PostUpdate. `run_if(in_state(...))` lọc điều kiện chạy; nó không xóa system khi trạng thái khác.

### Menu và màn kết thúc

Nguồn: `src/game.rs`, dòng 134–157.

```rust
 134 | // Board 18: both screens start a fresh or reset run through the same action.
 135 | fn show_menu(mut commands: Commands) {
 136 |     show_screen(
 137 |         &mut commands,
 138 |         GameState::Menu,
 139 |         "CROSSY RUN",
 140 |         "",
 141 |         "START GAME",
 142 |     );
 143 | }
 144 |
 145 | fn show_game_over(mut commands: Commands, score: Res<Score>) {
 146 |     let result = update_high_score(score.0);
 147 |     let best = format_high_score_result(result);
 148 |     let detail = format!("Score: {}\n{}", score.0, best);
 149 |
 150 |     show_screen(
 151 |         &mut commands,
 152 |         GameState::GameOver,
 153 |         "GAME OVER",
 154 |         &detail,
 155 |         "PLAY AGAIN",
 156 |     );
 157 | }
```

Dòng 135–143 gọi `show_screen` với Menu, tiêu đề CROSSY RUN, chuỗi chi tiết rỗng, nút START GAME. Vì chi tiết rỗng, menu hiện tại không hiển thị kỷ lục. Dòng 145–157 khi vào GameOver gọi `update_high_score`, dùng `format_high_score_result` tạo chữ kỷ lục, rồi ghép với điểm trên hai dòng, rồi gọi cùng hàm tạo màn với nút PLAY AGAIN. `&detail` mượn chuỗi để đưa vào tạo UI; không phải thay đổi điểm đã lưu.

### show_screen: cấu trúc giao diện

Nguồn: `src/game.rs`, dòng 214–270.

```rust
 214 | fn show_screen(commands: &mut Commands, state: GameState, title: &str, detail: &str, button: &str) {
 215 |     commands.spawn((
 216 |         DespawnOnExit(state),
 217 |         Node {
 218 |             width: percent(100),
 219 |             height: percent(100),
 220 |             flex_direction: FlexDirection::Column,
 221 |             justify_content: JustifyContent::Center,
 222 |             align_items: AlignItems::Center,
 223 |             row_gap: px(20),
 224 |             ..default()
 225 |         },
 226 |         BackgroundColor(Color::srgba(0.03, 0.07, 0.12, 0.85)),
 227 |         children![
 228 |             (
 229 |                 Text::new(title),
 230 |                 TextFont {
 231 |                     font_size: FontSize::Px(52.0),
 232 |                     ..default()
 233 |                 }
 234 |             ),
 235 |             (
 236 |                 Text::new(detail),
 237 |                 TextFont {
 238 |                     font_size: FontSize::Px(32.0),
 239 |                     ..default()
 240 |                 }
 241 |             ),
 242 |             (
 243 |                 Button,
 244 |                 Node {
 245 |                     width: px(240),
 246 |                     height: px(65),
 247 |                     justify_content: JustifyContent::Center,
 248 |                     align_items: AlignItems::Center,
 249 |                     ..default()
 250 |                 },
 251 |                 BackgroundColor(Color::srgb(0.21, 0.58, 0.33)),
 252 |                 children![(
 253 |                     Text::new(button),
 254 |                     TextFont {
 255 |                         font_size: FontSize::Px(28.0),
 256 |                         ..default()
 257 |                     }
 258 |                 )],
 259 |                 observe(start_game),
 260 |             ),
 261 |             (
 262 |                 Text::new("Press Enter"),
 263 |                 TextFont {
 264 |                     font_size: FontSize::Px(18.0),
 265 |                     ..default()
 266 |                 }
 267 |             ),
 268 |         ],
 269 |     ));
 270 | }
```

Dòng 214 nhận commands có thể sửa, state và ba chuỗi mượn `&str`. 215–226 tạo entity gốc phủ 100% rộng/cao, bố cục cột, canh giữa hai hướng, cách hàng 20 pixel và nền xanh đen có alpha .85. `DespawnOnExit(state)` gắn vòng đời UI với state: khi rời state tương ứng thì UI này được dọn. 227–234 tạo chữ tiêu đề cỡ 52; 235–241 tạo chữ chi tiết cỡ 32, kể cả khi chuỗi rỗng. `children![...]` mô tả các entity con.

Dòng 242–260 tạo nút kích thước 240×65, canh chữ giữa, nền xanh, chữ nút cỡ 28; `observe(start_game)` gắn xử lý kích hoạt. Dòng 261–267 tạo hướng dẫn `Press Enter` cỡ 18. `..default()` điền các trường Node/TextFont không khai báo, không có nghĩa mọi giá trị là 0.

### Từ thao tác tới state

Nguồn: `src/game.rs`, dòng 272–289.

```rust
 272 | fn start_game(_activate: On<Activate>, mut next_state: ResMut<NextState<GameState>>) {
 273 |     next_state.set(GameState::Playing);
 274 | }
 275 |
 276 | fn start_with_keyboard(
 277 |     keys: Res<ButtonInput<KeyCode>>,
 278 |     mut next_state: ResMut<NextState<GameState>>,
 279 | ) {
 280 |     if keys.just_pressed(KeyCode::Enter) {
 281 |         next_state.set(GameState::Playing);
 282 |     }
 283 | }
 284 |
 285 | fn restart(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
 286 |     if keys.just_pressed(KeyCode::KeyR) || keys.just_pressed(KeyCode::Enter) {
 287 |         next_state.set(GameState::Playing);
 288 |     }
 289 | }
```

Dòng 272–274: khi nút phát sự kiện Activate, `_activate` là tham số nhận nhưng không dùng; `next_state.set(Playing)` yêu cầu bắt đầu. 276–283: Enter ở Menu cũng yêu cầu Playing. 285–289: ở GameOver, R hoặc Enter yêu cầu Playing. Nút PLAY AGAIN dùng cùng `start_game`. Không có nút quay về Menu trong các hàm này.

### Đặt lại nhân vật

Nguồn: `src/player.rs`, dòng 150–159.

```rust
 150 | fn reset_player(player: Single<(&mut Player, &mut Transform)>) {
 151 |     let (mut player, mut transform) = player.into_inner();
 152 |
 153 |     player.grid_position = IVec2::ZERO;
 154 |     player.riding = None;
 155 |     player.hop = None;
 156 |     player.buffered_direction = None;
 157 |     transform.translation = Vec3::ZERO;
 158 |     transform.scale = Vec3::ONE;
 159 | }
```

Khi rời GameOver, đưa ô về (0,0), bỏ gỗ, bước nhảy và lệnh đệm; đặt vị trí về gốc, scale về (1,1,1). Reset world ở task 09, camera ở task 08, điểm ở task 12 và coin ở task 17. Các system này được đăng ký riêng, không phải một hàm tổng duy nhất.

### Các system của cảnh được bật theo trạng thái

Nguồn: `src/scene.rs`, dòng 100–138.

```rust
 100 | impl Plugin for ScenePlugin {
 101 |     fn build(&self, app: &mut App) {
 102 |         app.init_resource::<BlockedCells>();
 103 |         app.init_resource::<WorldGenerator>();
 104 |         app.init_resource::<CoinCount>();
 105 |         app.insert_resource(ClearColor(Color::srgb(0.75, 0.86, 0.91)));
 106 |         app.insert_resource(GlobalAmbientLight {
 107 |             brightness: 250.0,
 108 |             ..default()
 109 |         });
 110 |         app.add_systems(Startup, setup_scene);
 111 |         app.add_systems(Startup, show_coin_count);
 112 |         app.add_systems(OnEnter(GameState::Playing), show_coin_hud);
 113 |         app.add_systems(OnExit(GameState::Playing), hide_coin_hud);
 114 |
 115 |         let update_world = update_world.after(crate::camera::adjust_camera);
 116 |
 117 |         app.add_systems(Update, update_world.run_if(in_state(GameState::Playing)));
 118 |         app.add_systems(Update, move_vehicles.run_if(in_state(GameState::Playing)));
 119 |         app.add_systems(Update, move_trains.run_if(in_state(GameState::Playing)));
 120 |         app.add_systems(Update, move_logs.run_if(in_state(GameState::Playing)));
 121 |
 122 |         let ride_logs = ride_logs.after(move_logs);
 123 |         let ride_logs = ride_logs.after(crate::player::move_player);
 124 |
 125 |         app.add_systems(Update, ride_logs.run_if(in_state(GameState::Playing)));
 126 |
 127 |         let collision = check_vehicle_collision.after(move_vehicles);
 128 |         let collision = collision.after(move_trains);
 129 |         let collision = collision.after(crate::player::move_player);
 130 |
 131 |         app.add_systems(Update, collision.run_if(in_state(GameState::Playing)));
 132 |
 133 |         let collect_coins = collect_coins.after(crate::player::move_player);
 134 |
 135 |         app.add_systems(Update, collect_coins.run_if(in_state(GameState::Playing)));
 136 |         app.add_systems(OnExit(GameState::GameOver), reset_world);
 137 |         app.add_systems(OnExit(GameState::GameOver), reset_coin_count);
 138 |     }
```

Dòng 102–111 khởi tạo dữ liệu và dựng tài nguyên; 112–113 quản lý coin HUD; 115–135 đăng ký cập nhật world, xe, tàu, gỗ, va chạm và coin khi Playing với các phụ thuộc `.after` được ghi rõ. 136–137 reset world và coin khi rời GameOver. Khi review, bám đúng quan hệ `.after` trong code; thứ tự các dòng đăng ký không phải bằng chứng về thứ tự tuyệt đối của các system không liên quan.

## Dấu vết một lượt chơi

`Menu` được khởi tạo → `show_menu` tạo màn và gắn việc dọn khi rời Menu → nút hoặc Enter yêu cầu `Playing` → HUD hiện và các system gameplay đủ điều kiện chạy → va chạm/rơi/bị bỏ lại yêu cầu `GameOver` → khi vào GameOver, code tính kỷ lục rồi tạo màn kết thúc → nút, R hoặc Enter yêu cầu `Playing` → khi rời GameOver, các system reset người chơi, camera, world, điểm và coin; màn kết thúc được dọn, rồi lượt mới bắt đầu.

Đây là quan hệ giữa trạng thái và các handler được đăng ký; nếu muốn chứng minh thứ tự chi tiết của hai system cùng một giai đoạn thì cần tìm ràng buộc cụ thể trong code, không suy từ thứ tự các mũi tên mô tả ở đây.

## Đọc thêm kiến thức liên quan

Tham khảo thêm: [[Knowledge/Rust/if let|if let]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Bevy/Game state|Game state]], [[Knowledge/Bevy/ChildOf|ChildOf]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/17 - Nhặt và hiển thị coin|Task 17]] · [[Codebase/Review theo task/19 - Lưu và hiển thị điểm cao nhất|Task 19]] →
