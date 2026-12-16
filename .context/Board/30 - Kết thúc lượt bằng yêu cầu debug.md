---
status: To Do
milestone: 3
phase: rewrite
---
# 30 - Kết thúc lượt bằng yêu cầu debug

## Mục đích

Có đường kiểm tra kết thúc lượt trước khi nối các điều kiện thua của bản cũ.

## Phạm vi

GamePlugin nhận `RunRequest::End` trong `Playing` và chuyển sang `GameOver`. Dùng K của `DebugPlugin` để kích hoạt lúc phát triển. Các thẻ va chạm và camera sẽ gửi cùng yêu cầu khi nối gameplay.

## Kiểm tra trong game

Chạy `cargo run`. Kiểm tra K chỉ kết thúc lượt trong `Playing`. Vào `GameOver` rồi thử WASD và xác nhận nhân vật không bắt đầu cú nhảy mới.

## Đối chiếu

[`legacy-src/game/mod.rs`](../../legacy-src/game/mod.rs).

## Thứ tự

Sau [[Board/29 - Bắt đầu lượt chơi bằng yêu cầu Start|thẻ 29]].
