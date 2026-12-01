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

### show_game_over và save_high_score

Nguồn: `src/game.rs`, dòng 145–197.

```rust
 145 | fn show_game_over(mut commands: Commands, score: Res<Score>) {
 146 |     let best = save_high_score(score.0);
 147 |     let detail = format!("Score: {}\n{}", score.0, best);
 148 |
 149 |     show_screen(
 150 |         &mut commands,
 151 |         GameState::GameOver,
 152 |         "GAME OVER",
 153 |         &detail,
 154 |         "PLAY AGAIN",
 155 |     );
 156 | }
 157 |
 158 | // Board 19: keep the old record intact if reading or writing fails.
 159 | fn save_high_score(score: i32) -> String {
 160 |     let best = match fs::read_to_string(HIGH_SCORE_FILE) {
 161 |         Ok(contents) => {
 162 |             let contents = contents.trim();
 163 |             let parsed = contents.parse::<u32>();
 164 |
 165 |             match parsed {
 166 |                 Ok(best) => best,
 167 |                 Err(error) => {
 168 |                     error!("Cannot read high score from {HIGH_SCORE_FILE}: {error}");
 169 |                     return "Best: unavailable".to_string();
 170 |                 }
 171 |             }
 172 |         }
 173 |         Err(error) if error.kind() == ErrorKind::NotFound => 0,
 174 |         Err(error) => {
 175 |             error!("Cannot read high score from {HIGH_SCORE_FILE}: {error}");
 176 |             return "Best: unavailable".to_string();
 177 |         }
 178 |     };
 179 |
 180 |     let score = score as u32;
 181 |
 182 |     if score <= best {
 183 |         return format!("Best: {best}");
 184 |     }
 185 |
 186 |     if let Err(error) = fs::write(HIGH_SCORE_TEMP_FILE, score.to_string()) {
 187 |         error!("Cannot save high score to {HIGH_SCORE_TEMP_FILE}: {error}");
 188 |         return format!("Best: {score} (not saved)");
 189 |     }
 190 |
 191 |     if let Err(error) = fs::rename(HIGH_SCORE_TEMP_FILE, HIGH_SCORE_FILE) {
 192 |         error!("Cannot replace {HIGH_SCORE_FILE}: {error}");
 193 |         return format!("Best: {score} (not saved)");
 194 |     }
 195 |
 196 |     format!("Best: {score}")
 197 | }
```

Dòng 145–156 đọc điểm resource khi vào GameOver, gọi hàm lưu, ghép `Score: ...` và kết quả `Best: ...` rồi hiển thị. Dòng 159 nhận điểm `i32` và trả `String`. 160 gọi `fs::read_to_string`, tạo `Result`: `Ok(contents)` nếu đọc được, `Err(error)` khi lỗi.

Dòng 161–171 bỏ whitespace bằng `trim()`, thử parse số nguyên không âm `u32`; nội dung không hợp lệ thì log lỗi và trả `Best: unavailable`, không ghi đè file. 173: chỉ lỗi `NotFound` được xem là best 0; 174–177 các lỗi đọc khác trả unavailable, không coi là 0. Đây là hai nhánh khác nhau, không phải mọi lỗi đều được bỏ qua. `match` xét từng trường hợp; `if error.kind() == ...` ở đây là guard của nhánh.

Dòng 180 ép điểm sang `u32`; trong luồng hiện tại điểm bắt đầu 0 và chỉ tăng khi hàng mới lớn hơn điểm cũ, nên không âm. Nếu bất biến đó thay đổi, ép một số âm sang số không dấu sẽ không tự báo lỗi. Dòng 182: nếu điểm không lớn hơn best thì chỉ trả best, không ghi. Do đó chưa có file và điểm vẫn 0 thì cũng không tạo file.

Dòng 186–189 ghi điểm mới dưới dạng chữ vào file tạm; lỗi ghi => `Best: <score> (not saved)`. 191–194 đổi tên file tạm thành file đích; lỗi đổi tên cũng trả not saved và có thể còn file tạm. Dòng 196 trả best mới. Ghi tạm rồi rename giúp tránh ghi trực tiếp lên file cũ; bảo đảm chính xác của rename còn phụ thuộc hệ điều hành/hệ thống file, code không chứng minh tính bền vững khi mất điện. Điểm hiện ở menu vẫn trống, xem task 21.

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
