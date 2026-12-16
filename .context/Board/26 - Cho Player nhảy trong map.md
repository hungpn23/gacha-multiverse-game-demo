---
status: In Progress
milestone: 2
phase: rewrite
---
# 26 - Cho Player nhảy trong map

## Mục đích

Đưa điều khiển và quỹ đạo nhảy theo ô của Player từ bản cũ sang `src`.

## Phạm vi

- Một lần nhấn WASD hoặc phím mũi tên đi đúng một ô. Giữ phím không tự đi liên tục. Khi nhiều hướng cùng được ghi nhận trong một frame, bản cũ ưu tiên W/↑, S/↓, A/← rồi D/→.
- Giữ `Player.movement: Option<Movement>`, nội suy XZ bằng smoothstep, Y theo parabol cao `0.35 m` trong `0.12 s`. Đối chiếu mốc tick đầu với bản cũ. Khi đáp, chốt đúng ô và xóa `movement`. Đặt thời lượng và độ cao trong `player/config.rs`.
- Viết và kiểm tra từng phần nhỏ trên cảnh đang có. Thẻ 24 chốt ngoại hình và mốc Player. Thẻ 41 chặn ô đích trước khi nhận bước nhảy.

### Lệnh nhảy chờ

`Player.pending_movement_direction` là một field, giữ hướng đầu tiên nhận được khi đang nhảy và được lấy bằng `.take()` ở frame sau khi đáp. Đối chiếu tình huống vừa bắt đầu hướng chờ vừa có phím mới. Bản cũ có thể giữ phím mới cho cú tiếp theo ngay trong frame đó.

## Kiểm tra trong game

Chạy `cargo run`. Thử bốn hướng, giữ phím, nhấn nhanh nhiều hướng trong lúc nhảy và nhấn đồng thời hai hướng. Dùng P để đối chiếu ô đáp.

## Đối chiếu

[`legacy-src/player.rs`](../../legacy-src/player.rs), [`legacy-src/config.rs`](../../legacy-src/config.rs).

## Thứ tự

Sau [[Board/25 - In vị trí nhân vật bằng DebugPlugin|thẻ 25]].
