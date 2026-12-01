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

Nguồn: `src/game.rs`, dòng 134–143.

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
```

`show_menu` truyền `GameState::Menu`, tiêu đề `CROSSY RUN`, đối số chi tiết `""` và nút `START GAME` vào `show_screen`. Vì vậy code hiện tại không đọc hoặc hiển thị điểm cao nhất lúc mở menu.

### Kỷ lục hiện được đọc ở màn kết thúc

Nguồn: `src/game.rs`, dòng 145–212.

```rust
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
 158 |
 159 | enum HighScoreResult {
 160 |     Available(u32),
 161 |     Unavailable,
 162 |     NotSaved(u32),
 163 | }
 164 |
 165 | // Board 19: keep the old record intact if reading or writing fails.
 166 | fn update_high_score(score: i32) -> HighScoreResult {
 167 |     let best = match fs::read_to_string(HIGH_SCORE_FILE) {
 168 |         Ok(contents) => {
 169 |             let contents = contents.trim();
 170 |             let parsed = contents.parse::<u32>();
 171 |
 172 |             match parsed {
 173 |                 Ok(best) => best,
 174 |                 Err(error) => {
 175 |                     error!("Cannot read high score from {HIGH_SCORE_FILE}: {error}");
 176 |                     return HighScoreResult::Unavailable;
 177 |                 }
 178 |             }
 179 |         }
 180 |         Err(error) if error.kind() == ErrorKind::NotFound => 0,
 181 |         Err(error) => {
 182 |             error!("Cannot read high score from {HIGH_SCORE_FILE}: {error}");
 183 |             return HighScoreResult::Unavailable;
 184 |         }
 185 |     };
 186 |
 187 |     let score = score as u32;
 188 |
 189 |     if score <= best {
 190 |         return HighScoreResult::Available(best);
 191 |     }
 192 |
 193 |     if let Err(error) = fs::write(HIGH_SCORE_TEMP_FILE, score.to_string()) {
 194 |         error!("Cannot save high score to {HIGH_SCORE_TEMP_FILE}: {error}");
 195 |         return HighScoreResult::NotSaved(score);
 196 |     }
 197 |
 198 |     if let Err(error) = fs::rename(HIGH_SCORE_TEMP_FILE, HIGH_SCORE_FILE) {
 199 |         error!("Cannot replace {HIGH_SCORE_FILE}: {error}");
 200 |         return HighScoreResult::NotSaved(score);
 201 |     }
 202 |
 203 |     HighScoreResult::Available(score)
 204 | }
 205 |
 206 | fn format_high_score_result(result: HighScoreResult) -> String {
 207 |     match result {
 208 |         HighScoreResult::Available(best) => format!("Best: {best}"),
 209 |         HighScoreResult::Unavailable => "Best: unavailable".to_string(),
 210 |         HighScoreResult::NotSaved(score) => format!("Best: {score} (not saved)"),
 211 |     }
 212 | }
```

`show_game_over` gọi `update_high_score(score.0)` để đọc và có thể ghi khi vượt kỷ lục, rồi gọi `format_high_score_result` để tạo chữ hiển thị. Do đó không thể coi việc gọi lại hàm này khi mở menu là thao tác chỉ đọc nếu không phân tích điều kiện và tác dụng ghi. Task 19 giải thích đầy đủ các nhánh file không tồn tại, dữ liệu lỗi và lỗi truy cập. Khi task 21 được triển khai cần đối chiếu lại code và cập nhật chương này; tài liệu hiện tại không đề xuất rằng mã đó đã được viết.

## Đọc thêm kiến thức liên quan

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Result|Result]], [[Knowledge/Bevy/Game state|Game state]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/20 - Tăng độ khó theo quãng đường|Task 20]]
