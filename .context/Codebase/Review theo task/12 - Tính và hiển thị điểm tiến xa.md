---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/game.rs"
  - ".context/Board/12 - Tính và hiển thị điểm tiến xa.md"
verified_at: 2026-12-01
---

# 12 - Tính và hiển thị điểm tiến xa

Thẻ gốc: [[Board/12 - Tính và hiển thị điểm tiến xa|12 - Tính và hiển thị điểm tiến xa]].

Mục tiêu: điểm là hàng xa nhất đã đi tới, không phải tổng số lần nhảy hay số coin.

## Đọc code theo từng đoạn

### Dữ liệu và đăng ký

Nguồn: `src/game.rs`, dòng 17–21.

```rust
  17 | #[derive(Default, Resource)]
  18 | struct Score(i32);
  19 |
  20 | #[derive(Component)]
  21 | struct ScoreLabel;
```

`Score(i32)` là tuple struct có một số nguyên, được đánh dấu Resource và có mặc định 0. `ScoreLabel` là marker để tìm entity chữ. Dấu `.0` trên tuple struct chọn trường đầu tiên. Xem [[Knowledge/Rust/Tuple|tuple]] và [[Knowledge/Bevy/ResMut|ResMut]].

### Đăng ký theo trạng thái

Nguồn: `src/game.rs`, dòng 31–54.

```rust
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
```

Dòng 34 tạo resource điểm; 35 tạo HUD một lần; 41–42 hiện/ẩn khi vào/rời Playing. 44–46 yêu cầu `update_score` sau `move_player` và chỉ chạy khi Playing. 48 yêu cầu reset khi rời GameOver. Các dòng còn lại điều khiển menu và điều kiện thua, xem task 18.

### show_score, update_score và reset_score

Nguồn: `src/game.rs`, dòng 58–103.

```rust
  58 | // Board 12: score only increases when the player reaches a new furthest row.
  59 | fn show_score(mut commands: Commands) {
  60 |     commands.spawn((
  61 |         ScoreLabel,
  62 |         Visibility::Hidden,
  63 |         Text::new("0"),
  64 |         TextFont {
  65 |             font_size: FontSize::Px(48.0),
  66 |             ..default()
  67 |         },
  68 |         Node {
  69 |             position_type: PositionType::Absolute,
  70 |             top: px(20),
  71 |             left: px(24),
  72 |             ..default()
  73 |         },
  74 |     ));
  75 | }
  76 |
  77 | fn show_score_hud(mut label: Single<&mut Visibility, With<ScoreLabel>>) {
  78 |     **label = Visibility::Inherited;
  79 | }
  80 |
  81 | fn hide_score_hud(mut label: Single<&mut Visibility, With<ScoreLabel>>) {
  82 |     **label = Visibility::Hidden;
  83 | }
  84 |
  85 | fn update_score(
  86 |     player: Single<&Player>,
  87 |     mut score: ResMut<Score>,
  88 |     mut label: Single<&mut Text, With<ScoreLabel>>,
  89 | ) {
  90 |     let progress_rows = -player.grid_position.y;
  91 |
  92 |     if progress_rows <= score.0 {
  93 |         return;
  94 |     }
  95 |
  96 |     score.0 = progress_rows;
  97 |     label.0 = progress_rows.to_string();
  98 | }
  99 |
 100 | fn reset_score(mut score: ResMut<Score>, mut label: Single<&mut Text, With<ScoreLabel>>) {
 101 |     score.0 = 0;
 102 |     label.0 = "0".to_string();
 103 | }
```

Dòng 59–74 tạo entity chữ `0`, ban đầu ẩn, cỡ 48 pixel giao diện, đặt cách trên 20 và trái 24; `Node` là bố cục UI. Dòng 77–83 chuyển visibility sang kế thừa hoặc ẩn khi đổi trạng thái; `**label` truy cập giá trị phía trong wrapper và tham chiếu có thể sửa. Xem [[Knowledge/Bevy/Node|Node]], [[Knowledge/Bevy/Text|Text]], [[Knowledge/Bevy/Visibility|Visibility]].

Dòng 85–89 system nhận nhân vật, điểm dùng chung được sửa và đúng một chữ điểm. Dòng 90 đổi hàng Z âm thành điểm dương: `progress_rows = -grid_position.y`. Dòng 92 thoát nếu `progress_rows <= score.0`; dòng 96–97 lưu số mới và chuyển sang chuỗi hiển thị. Ví dụ đi từ 0 tới -3 được điểm 3; lùi về -1 rồi tới -3 vẫn 3; tới -4 mới thành 4. Đi ngang không đổi điểm. Việc chỉ cập nhật ô khi đáp có nghĩa điểm cũng theo ô đã đáp. Dòng 100–103 reset cả dữ liệu lẫn chữ về 0.

## Đọc thêm kiến thức liên quan

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Bevy/Game state|Game state]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/11 - Cho xe chạy trên các hàng đường|Task 11]] · [[Codebase/Review theo task/13 - Va chạm xe và kết thúc lượt chơi|Task 13]] →
