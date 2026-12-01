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

Nguồn: `src/game.rs`, dòng 1–52.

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
  43 |         let update_score = update_score.after(move_player);
  44 |         app.add_systems(Update, update_score.run_if(in_state(GameState::Playing)));
  45 |         app.add_systems(OnEnter(GameState::GameOver), show_game_over);
  46 |         app.add_systems(OnExit(GameState::GameOver), reset_score);
  47 |         app.add_systems(Update, restart.run_if(in_state(GameState::GameOver)));
  48 |         let check = check_left_behind.after(TransformSystems::Propagate);
  49 |         let check = check.after(CameraUpdateSystems);
  50 |         app.add_systems(PostUpdate, check.run_if(in_state(GameState::Playing)));
  51 |     }
  52 | }
```

Dòng 1 nhập thao tác file và loại lỗi dùng cho kỷ lục; 3–8 nhập các kiểu Bevy, cập nhật camera/transform, và widget nút. 10 nhập Player và system di chuyển. 12–21 định nghĩa plugin, tên file và dữ liệu điểm; xem task 12 và 19. 23–29: enum có ba biến thể `Menu`, `Playing`, `GameOver`; `#[default]` chọn Menu ban đầu. `#[derive(...)]` sinh các trait cần để Bevy dùng enum làm state; `Clone`/`Copy` cho phép sao chép giá trị nhỏ, `Eq`/`PartialEq` so sánh, `Hash` hỗ trợ cơ chế tra cứu, `Debug` hỗ trợ hiển thị debug. Xem [[Knowledge/Rust/Enum|enum]], [[Knowledge/Rust/derive|derive]], [[Knowledge/Rust/Trait|trait]].

Dòng 31–52: `init_state` khởi tạo state, `init_resource` tạo điểm, Startup tạo HUD. `OnEnter(Menu)` dựng menu, Update khi Menu nhận Enter; `OnEnter(Playing)` hiện HUD và `OnExit(Playing)` ẩn HUD. Sau di chuyển cập nhật điểm. `OnEnter(GameOver)` dựng màn kết thúc và lưu điểm; `OnExit(GameOver)` đặt lại điểm; trong GameOver nhận phím restart. Cuối cùng đăng ký kiểm tra bỏ lại ở PostUpdate. `run_if(in_state(...))` lọc điều kiện chạy; nó không xóa system khi trạng thái khác.

### Menu và màn kết thúc

Nguồn: `src/game.rs`, dòng 123–144.

```rust
 123 | // Board 18: both screens start a fresh or reset run through the same action.
 124 | fn show_menu(mut commands: Commands) {
 125 |     show_screen(
 126 |         &mut commands,
 127 |         GameState::Menu,
 128 |         "CROSSY RUN",
 129 |         "",
 130 |         "START GAME",
 131 |     );
 132 | }
 133 |
 134 | fn show_game_over(mut commands: Commands, score: Res<Score>) {
 135 |     let best = save_high_score(score.0);
 136 |     let detail = format!("Score: {}\n{}", score.0, best);
 137 |     show_screen(
 138 |         &mut commands,
 139 |         GameState::GameOver,
 140 |         "GAME OVER",
 141 |         &detail,
 142 |         "PLAY AGAIN",
 143 |     );
 144 | }
```

Dòng 124–132 gọi `show_screen` với Menu, tiêu đề CROSSY RUN, chuỗi chi tiết rỗng, nút START GAME. Vì chi tiết rỗng, menu hiện tại không hiển thị kỷ lục. Dòng 134–144 khi vào GameOver gọi `save_high_score`, format điểm và kết quả kỷ lục trên hai dòng, rồi gọi cùng hàm tạo màn với nút PLAY AGAIN. `&detail` mượn chuỗi để đưa vào tạo UI; không phải thay đổi điểm đã lưu.

### show_screen: cấu trúc giao diện

Nguồn: `src/game.rs`, dòng 182–238.

```rust
 182 | fn show_screen(commands: &mut Commands, state: GameState, title: &str, detail: &str, button: &str) {
 183 |     commands.spawn((
 184 |         DespawnOnExit(state),
 185 |         Node {
 186 |             width: percent(100),
 187 |             height: percent(100),
 188 |             flex_direction: FlexDirection::Column,
 189 |             justify_content: JustifyContent::Center,
 190 |             align_items: AlignItems::Center,
 191 |             row_gap: px(20),
 192 |             ..default()
 193 |         },
 194 |         BackgroundColor(Color::srgba(0.03, 0.07, 0.12, 0.85)),
 195 |         children![
 196 |             (
 197 |                 Text::new(title),
 198 |                 TextFont {
 199 |                     font_size: FontSize::Px(52.0),
 200 |                     ..default()
 201 |                 }
 202 |             ),
 203 |             (
 204 |                 Text::new(detail),
 205 |                 TextFont {
 206 |                     font_size: FontSize::Px(32.0),
 207 |                     ..default()
 208 |                 }
 209 |             ),
 210 |             (
 211 |                 Button,
 212 |                 Node {
 213 |                     width: px(240),
 214 |                     height: px(65),
 215 |                     justify_content: JustifyContent::Center,
 216 |                     align_items: AlignItems::Center,
 217 |                     ..default()
 218 |                 },
 219 |                 BackgroundColor(Color::srgb(0.21, 0.58, 0.33)),
 220 |                 children![(
 221 |                     Text::new(button),
 222 |                     TextFont {
 223 |                         font_size: FontSize::Px(28.0),
 224 |                         ..default()
 225 |                     }
 226 |                 )],
 227 |                 observe(start_game),
 228 |             ),
 229 |             (
 230 |                 Text::new("Press Enter"),
 231 |                 TextFont {
 232 |                     font_size: FontSize::Px(18.0),
 233 |                     ..default()
 234 |                 }
 235 |             ),
 236 |         ],
 237 |     ));
 238 | }
```

Dòng 182 nhận commands có thể sửa, state và ba chuỗi mượn `&str`. 183–194 tạo entity gốc phủ 100% rộng/cao, bố cục cột, canh giữa hai hướng, cách hàng 20 pixel và nền xanh đen có alpha .85. `DespawnOnExit(state)` gắn vòng đời UI với state: khi rời state tương ứng thì UI này được dọn. 195–202 tạo chữ tiêu đề cỡ 52; 203–209 tạo chữ chi tiết cỡ 32, kể cả khi chuỗi rỗng. `children![...]` mô tả các entity con.

Dòng 210–228 tạo nút kích thước 240×65, canh chữ giữa, nền xanh, chữ nút cỡ 28; `observe(start_game)` gắn xử lý kích hoạt. Dòng 229–235 tạo hướng dẫn `Press Enter` cỡ 18. `..default()` điền các trường Node/TextFont không khai báo, không có nghĩa mọi giá trị là 0.

### Từ thao tác tới state

Nguồn: `src/game.rs`, dòng 240–257.

```rust
 240 | fn start_game(_activate: On<Activate>, mut next_state: ResMut<NextState<GameState>>) {
 241 |     next_state.set(GameState::Playing);
 242 | }
 243 |
 244 | fn start_with_keyboard(
 245 |     keys: Res<ButtonInput<KeyCode>>,
 246 |     mut next_state: ResMut<NextState<GameState>>,
 247 | ) {
 248 |     if keys.just_pressed(KeyCode::Enter) {
 249 |         next_state.set(GameState::Playing);
 250 |     }
 251 | }
 252 |
 253 | fn restart(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
 254 |     if keys.just_pressed(KeyCode::KeyR) || keys.just_pressed(KeyCode::Enter) {
 255 |         next_state.set(GameState::Playing);
 256 |     }
 257 | }
```

Dòng 240–242: khi nút phát sự kiện Activate, `_activate` là tham số nhận nhưng không dùng; `next_state.set(Playing)` yêu cầu bắt đầu. 244–251: Enter ở Menu cũng yêu cầu Playing. 253–257: ở GameOver, R hoặc Enter yêu cầu Playing. Nút PLAY AGAIN dùng cùng `start_game`. Không có nút quay về Menu trong các hàm này.

### Đặt lại nhân vật

Nguồn: `src/player.rs`, dòng 34–42.

```rust
  34 | fn reset_player(player: Single<(&mut Player, &mut Transform)>) {
  35 |     let (mut player, mut transform) = player.into_inner();
  36 |     player.grid_position = IVec2::ZERO;
  37 |     player.riding = None;
  38 |     player.hop = None;
  39 |     player.buffered_direction = None;
  40 |     transform.translation = Vec3::ZERO;
  41 |     transform.scale = Vec3::ONE;
  42 | }
```

Khi rời GameOver, đưa ô về (0,0), bỏ gỗ, bước nhảy và lệnh đệm; đặt vị trí về gốc, scale về (1,1,1). Reset world ở task 09, camera ở task 08, điểm ở task 12 và coin ở task 17. Các system này được đăng ký riêng, không phải một hàm tổng duy nhất.

### Các system của cảnh được bật theo trạng thái

Nguồn: `src/scene.rs`, dòng 99–129.

```rust
  99 | impl Plugin for ScenePlugin {
 100 |     fn build(&self, app: &mut App) {
 101 |         app.init_resource::<BlockedCells>();
 102 |         app.init_resource::<WorldGen>();
 103 |         app.init_resource::<CoinCount>();
 104 |         app.insert_resource(ClearColor(Color::srgb(0.75, 0.86, 0.91)));
 105 |         app.insert_resource(GlobalAmbientLight {
 106 |             brightness: 250.0,
 107 |             ..default()
 108 |         });
 109 |         app.add_systems(Startup, setup_scene);
 110 |         app.add_systems(Startup, show_coin_count);
 111 |         app.add_systems(OnEnter(GameState::Playing), show_coin_hud);
 112 |         app.add_systems(OnExit(GameState::Playing), hide_coin_hud);
 113 |         let update_world = update_world.after(crate::camera::adjust_camera);
 114 |         app.add_systems(Update, update_world.run_if(in_state(GameState::Playing)));
 115 |         app.add_systems(Update, move_vehicles.run_if(in_state(GameState::Playing)));
 116 |         app.add_systems(Update, move_trains.run_if(in_state(GameState::Playing)));
 117 |         app.add_systems(Update, move_logs.run_if(in_state(GameState::Playing)));
 118 |         let ride_logs = ride_logs.after(move_logs);
 119 |         let ride_logs = ride_logs.after(crate::player::move_player);
 120 |         app.add_systems(Update, ride_logs.run_if(in_state(GameState::Playing)));
 121 |         let collision = check_vehicle_collision.after(move_vehicles);
 122 |         let collision = collision.after(move_trains);
 123 |         let collision = collision.after(crate::player::move_player);
 124 |         app.add_systems(Update, collision.run_if(in_state(GameState::Playing)));
 125 |         let collect_coins = collect_coins.after(crate::player::move_player);
 126 |         app.add_systems(Update, collect_coins.run_if(in_state(GameState::Playing)));
 127 |         app.add_systems(OnExit(GameState::GameOver), reset_world);
 128 |         app.add_systems(OnExit(GameState::GameOver), reset_coin_count);
 129 |     }
```

Dòng 101–110 khởi tạo dữ liệu và dựng tài nguyên; 111–112 quản lý coin HUD; 113–126 đăng ký cập nhật world, xe, tàu, gỗ, va chạm và coin khi Playing với các phụ thuộc `.after` được ghi rõ. 127–128 reset world và coin khi rời GameOver. Khi review, bám đúng quan hệ `.after` trong code; thứ tự các dòng đăng ký không phải bằng chứng về thứ tự tuyệt đối của các system không liên quan.

## Dấu vết một lượt chơi

`Menu` được khởi tạo → `show_menu` tạo màn và gắn việc dọn khi rời Menu → nút hoặc Enter yêu cầu `Playing` → HUD hiện và các system gameplay đủ điều kiện chạy → va chạm/rơi/bị bỏ lại yêu cầu `GameOver` → khi vào GameOver, code tính kỷ lục rồi tạo màn kết thúc → nút, R hoặc Enter yêu cầu `Playing` → khi rời GameOver, các system reset người chơi, camera, world, điểm và coin; màn kết thúc được dọn, rồi lượt mới bắt đầu.

Đây là quan hệ giữa trạng thái và các handler được đăng ký; nếu muốn chứng minh thứ tự chi tiết của hai system cùng một giai đoạn thì cần tìm ràng buộc cụ thể trong code, không suy từ thứ tự các mũi tên mô tả ở đây.

## Đọc thêm kiến thức liên quan

Tham khảo thêm: [[Knowledge/Rust/if let|if let]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Bevy/Game state|Game state]], [[Knowledge/Bevy/ChildOf|ChildOf]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/17 - Nhặt và hiển thị coin|Task 17]] · [[Codebase/Review theo task/19 - Lưu và hiển thị điểm cao nhất|Task 19]] →
