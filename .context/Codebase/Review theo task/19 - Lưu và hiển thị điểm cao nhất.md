---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/game.rs"
  - ".context/Board/19 - Lưu và hiển thị điểm cao nhất.md"
verified_at: 2026-12-01
---

# 19 - Lưu và hiển thị điểm cao nhất

Thẻ gốc: [[Board/19 - Lưu và hiển thị điểm cao nhất|19 - Lưu và hiển thị điểm cao nhất]].

Mục tiêu: đọc chính xác cách giữ kỷ lục qua các lần chạy, bao gồm đường dẫn, parse, lỗi đọc/ghi và các trường hợp không tạo file.

## Đọc code theo từng đoạn

### Tên file và nơi hiển thị

Nguồn: `src/game.rs`, dòng 14–15.

```rust
  14 | const HIGH_SCORE_FILE: &str = "highscore.txt";
  15 | const HIGH_SCORE_TEMP_FILE: &str = "highscore.tmp";
```

`HIGH_SCORE_FILE` là `highscore.txt`; `HIGH_SCORE_TEMP_FILE` là `highscore.tmp`. Chúng là đường dẫn tương đối với thư mục làm việc của tiến trình, thường là root nếu chạy `cargo run` từ root. `.gitignore` bỏ qua cả hai. Không nhầm file tạm khi ghi với một bản sao lưu lịch sử.

### show_game_over và xử lý kỷ lục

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

Dòng 145–157 lấy điểm khi vào GameOver, gọi `update_high_score`, chuyển kết quả thành chữ bằng `format_high_score_result`, rồi hiển thị cùng điểm hiện tại.

Dòng 159–163 khai báo `HighScoreResult`: `Available(best)` mang kỷ lục đã có hoặc đã lưu, `Unavailable` biểu thị không đọc được điểm cũ, còn `NotSaved(score)` biểu thị điểm mới chưa ghi được. Các trạng thái này phân biệt việc xử lý file với việc tạo chữ.

Dòng 166–185 đọc file và thử chuyển nội dung thành số không âm. Nếu file chưa tồn tại, code coi điểm cũ là 0; nếu nội dung không hợp lệ hoặc đọc lỗi khác, code ghi log và trả `Unavailable`, không ghi đè file cũ. `match` chọn cách xử lý theo từng kết quả.

Dòng 187–190 đổi điểm sang `u32` và trả kỷ lục cũ nếu điểm mới không lớn hơn. Trong luồng hiện tại điểm bắt đầu 0 và chỉ tăng; nếu bất biến đó thay đổi, ép một số âm sang số không dấu sẽ không tự báo lỗi. Do đó khi chưa có file và điểm vẫn 0, code cũng không tạo file.

Dòng 193–203 ghi điểm mới vào file tạm rồi đổi tên thành file đích. Nếu một trong hai bước lỗi, code trả `NotSaved(score)`; lỗi đổi tên có thể để lại file tạm. Ghi tạm rồi rename giúp tránh ghi trực tiếp lên file cũ; tính bền vững còn phụ thuộc hệ điều hành và hệ thống file.

Dòng 206–212 chỉ định dạng kết quả thành `Best: <best>`, `Best: unavailable` hoặc `Best: <score> (not saved)`. Điểm hiện ở menu vẫn trống, xem task 21.

## Các trường hợp file và điểm

- Chưa có file, kết thúc với 0: best tạm xem là 0, `0 <= 0`, hiển thị Best 0 và không tạo file.
- Chưa có file, kết thúc với 5: best cũ là 0, 5 lớn hơn nên ghi file tạm rồi thử đổi tên; nếu thành công hiển thị Best 5.
- File chứa `5`, lượt sau đạt 3 hoặc 5: không ghi lại file, hiển thị Best 5.
- File chứa `5`, lượt sau đạt 8: thử ghi và thay file; thành công thì Best 8, thất bại thì báo `Best: 8 (not saved)`.
- File chứa chữ không parse được hoặc gặp lỗi đọc khác NotFound: báo `Best: unavailable` và không ghi đè file cũ. Mở menu không kích hoạt hàm này trong code hiện tại.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/u32|u32]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Result|Result]], [[Knowledge/Rust/match|match]], [[Knowledge/Rust/as|as]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/18 - Menu, màn kết thúc và chơi lại|Task 18]] · [[Codebase/Review theo task/20 - Tăng độ khó theo quãng đường|Task 20]] →
