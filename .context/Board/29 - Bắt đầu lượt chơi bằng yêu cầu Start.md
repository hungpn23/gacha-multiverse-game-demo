---
status: To Do
milestone: 3
phase: rewrite
---
# 29 - Bắt đầu lượt chơi bằng yêu cầu Start

## Mục đích

Đưa trạng thái Menu và thao tác Enter bắt đầu chơi vào `GamePlugin`.

## Phạm vi

Dùng `GameState` và `RunRequest` để `GamePlugin` xử lý chuyển trạng thái. Bắt đầu ở `Menu`, Enter vào `Playing`. Giữ Enter là điều khiển của game khi tắt debug. Player chỉ nhận điều khiển di chuyển trong `Playing`. Nút bấm và màn hình được đưa vào ở thẻ 39.

## Kiểm tra trong game

Chạy `cargo run`. Nhấn W trước khi bắt đầu, Player đứng yên. Nhấn Enter, sau đó W đi đúng một ô. Nhấn Enter tiếp trong lúc chơi không khởi động lại lượt.

## Đối chiếu

[`legacy-src/game/mod.rs`](../../legacy-src/game/mod.rs), [`legacy-src/game/screens.rs`](../../legacy-src/game/screens.rs).

## Thứ tự

Sau [[Board/28 - Cho camera bám hàng xa nhất|thẻ 28]].
