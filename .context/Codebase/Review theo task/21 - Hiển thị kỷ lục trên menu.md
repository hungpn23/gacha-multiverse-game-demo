---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/game.rs"
  - ".context/Board/21 - Hiển thị kỷ lục trên menu.md"
verified_at: 2026-12-01
---

# 21 - Hiển thị kỷ lục trên menu

Thẻ gốc: [[Board/21 - Hiển thị kỷ lục trên menu|21 - Hiển thị kỷ lục trên menu]].

Thẻ này vẫn **To Do** tại thời điểm đối chiếu. Mục tiêu là hiện kỷ lục ngay khi mở menu, kể cả 0 khi chưa có file; mở menu không được thay đổi kỷ lục. Vì chưa triển khai, chương này chỉ chỉ ra điểm đọc code và khoảng trống hiện tại, không mô tả chức năng như đã tồn tại.

## Đọc code theo từng đoạn

### Menu hiện tại để detail rỗng

Nguồn: `src/game.rs`, dòng 123–132.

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
```

`show_menu` truyền `GameState::Menu`, tiêu đề `CROSSY RUN`, đối số chi tiết `""` và nút `START GAME` vào `show_screen`. Vì vậy code hiện tại không đọc hoặc hiển thị điểm cao nhất lúc mở menu.

### Kỷ lục hiện được đọc ở màn kết thúc

Nguồn: `src/game.rs`, dòng 134–180.

```rust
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
 145 |
 146 | // Board 19: keep the old record intact if reading or writing fails.
 147 | #[rustfmt::skip]
 148 | fn save_high_score(score: i32) -> String {
 149 |     let best = match fs::read_to_string(HIGH_SCORE_FILE) {
 150 |         Ok(contents) => {
 151 |             let contents = contents.trim();
 152 |             let parsed = contents.parse::<u32>();
 153 |             match parsed {
 154 |                 Ok(best) => best,
 155 |                 Err(error) => {
 156 |                     error!("Cannot read high score from {HIGH_SCORE_FILE}: {error}");
 157 |                     return "Best: unavailable".to_string();
 158 |                 }
 159 |             }
 160 |         }
 161 |         Err(error) if error.kind() == ErrorKind::NotFound => 0,
 162 |         Err(error) => {
 163 |             error!("Cannot read high score from {HIGH_SCORE_FILE}: {error}");
 164 |             return "Best: unavailable".to_string();
 165 |         }
 166 |     };
 167 |
 168 |     let score = score as u32;
 169 |     if score <= best { return format!("Best: {best}"); }
 170 |
 171 |     if let Err(error) = fs::write(HIGH_SCORE_TEMP_FILE, score.to_string()) {
 172 |         error!("Cannot save high score to {HIGH_SCORE_TEMP_FILE}: {error}");
 173 |         return format!("Best: {score} (not saved)");
 174 |     }
 175 |     if let Err(error) = fs::rename(HIGH_SCORE_TEMP_FILE, HIGH_SCORE_FILE) {
 176 |         error!("Cannot replace {HIGH_SCORE_FILE}: {error}");
 177 |         return format!("Best: {score} (not saved)");
 178 |     }
 179 |     format!("Best: {score}")
 180 | }
```

`show_game_over` gọi `save_high_score(score.0)`; hàm đó vừa đọc vừa có khả năng ghi khi vượt kỷ lục. Do đó không thể coi việc gọi lại hàm này khi mở menu là thao tác chỉ đọc nếu không phân tích điều kiện và tác dụng ghi. Task 19 giải thích đầy đủ các nhánh file không tồn tại, dữ liệu lỗi và lỗi truy cập. Khi task 21 được triển khai cần đối chiếu lại code và cập nhật chương này; tài liệu hiện tại không đề xuất rằng mã đó đã được viết.

## Đọc thêm kiến thức liên quan

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Result|Result]], [[Knowledge/Bevy/Game state|Game state]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/20 - Tăng độ khó theo quãng đường|Task 20]]
