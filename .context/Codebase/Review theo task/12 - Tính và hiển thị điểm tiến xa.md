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

Nguồn: `src/game.rs`, dòng 31–50.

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
  43 |         let update_score = update_score.after(move_player);
  44 |         app.add_systems(Update, update_score.run_if(in_state(GameState::Playing)));
  45 |         app.add_systems(OnEnter(GameState::GameOver), show_game_over);
  46 |         app.add_systems(OnExit(GameState::GameOver), reset_score);
  47 |         app.add_systems(Update, restart.run_if(in_state(GameState::GameOver)));
  48 |         let check = check_left_behind.after(TransformSystems::Propagate);
  49 |         let check = check.after(CameraUpdateSystems);
  50 |         app.add_systems(PostUpdate, check.run_if(in_state(GameState::Playing)));
```

Dòng 34 tạo resource điểm; 35 tạo HUD một lần; 41–42 hiện/ẩn khi vào/rời Playing. 43–44 yêu cầu `update_score` sau `move_player` và chỉ chạy khi Playing. 46 yêu cầu reset khi rời GameOver. Các dòng còn lại điều khiển menu và điều kiện thua, xem task 18.

### show_score, update_score và reset_score

Nguồn: `src/game.rs`, dòng 54–96.

```rust
  54 | // Board 12: score only increases when the player reaches a new furthest row.
  55 | fn show_score(mut commands: Commands) {
  56 |     commands.spawn((
  57 |         ScoreLabel,
  58 |         Visibility::Hidden,
  59 |         Text::new("0"),
  60 |         TextFont {
  61 |             font_size: FontSize::Px(48.0),
  62 |             ..default()
  63 |         },
  64 |         Node {
  65 |             position_type: PositionType::Absolute,
  66 |             top: px(20),
  67 |             left: px(24),
  68 |             ..default()
  69 |         },
  70 |     ));
  71 | }
  72 |
  73 | fn show_score_hud(mut label: Single<&mut Visibility, With<ScoreLabel>>) {
  74 |     **label = Visibility::Inherited;
  75 | }
  76 |
  77 | fn hide_score_hud(mut label: Single<&mut Visibility, With<ScoreLabel>>) {
  78 |     **label = Visibility::Hidden;
  79 | }
  80 |
  81 | #[rustfmt::skip]
  82 | fn update_score(
  83 |     player: Single<&Player>,
  84 |     mut score: ResMut<Score>,
  85 |     mut label: Single<&mut Text, With<ScoreLabel>>,
  86 | ) {
  87 |     let row = -player.grid_position.y;
  88 |     if row <= score.0 { return; }
  89 |     score.0 = row;
  90 |     label.0 = row.to_string();
  91 | }
  92 |
  93 | fn reset_score(mut score: ResMut<Score>, mut label: Single<&mut Text, With<ScoreLabel>>) {
  94 |     score.0 = 0;
  95 |     label.0 = "0".to_string();
  96 | }
```

Dòng 55–70 tạo entity chữ `0`, ban đầu ẩn, cỡ 48 pixel giao diện, đặt cách trên 20 và trái 24; `Node` là bố cục UI. Dòng 73–79 chuyển visibility sang kế thừa hoặc ẩn khi đổi trạng thái; `**label` truy cập giá trị phía trong wrapper và tham chiếu có thể sửa. Xem [[Knowledge/Bevy/Node|Node]], [[Knowledge/Bevy/Text|Text]], [[Knowledge/Bevy/Visibility|Visibility]].

Dòng 82–86 system nhận nhân vật, điểm dùng chung được sửa và đúng một chữ điểm. Dòng 87 đổi hàng Z âm thành điểm dương: `row = -grid_position.y`. Dòng 88 thoát nếu `row <= score.0`; dòng 89–90 lưu số mới và chuyển sang chuỗi hiển thị. Ví dụ đi từ 0 tới -3 được điểm 3; lùi về -1 rồi tới -3 vẫn 3; tới -4 mới thành 4. Đi ngang không đổi điểm. Việc chỉ cập nhật ô khi đáp có nghĩa điểm cũng theo ô đã đáp. Dòng 93–96 reset cả dữ liệu lẫn chữ về 0.

## Đọc thêm kiến thức liên quan

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Bevy/Game state|Game state]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/11 - Cho xe chạy trên các hàng đường|Task 11]] · [[Codebase/Review theo task/13 - Va chạm xe và kết thúc lượt chơi|Task 13]] →
