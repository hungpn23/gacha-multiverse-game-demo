---
status: To Do
milestone: 6
phase: rewrite
---
# 39 - Nối nút bắt đầu và chơi lại với GamePlugin

## Mục đích

Khôi phục menu, màn thua và các thao tác bắt đầu, chơi lại của bản cũ.

## Phạm vi

Dựng lại màn CROSSY RUN và GAME OVER, nút START GAME và PLAY AGAIN, gợi ý Enter. UI gửi cùng yêu cầu bắt đầu với bàn phím. Dọn màn cũ khi đổi trạng thái. Điểm lượt và kỷ lục trên màn thua được nối ở thẻ 43 và 45.

## Kiểm tra trong game

Chạy `cargo run` với debug tắt. Bắt đầu bằng nút, chơi đến khi bị xe cán, chơi lại bằng nút. Lặp lại bằng Enter ở menu và R/Enter ở màn thua. Một lượt mới luôn bắt đầu sạch.

## Đối chiếu

[`legacy-src/game/screens.rs`](../../legacy-src/game/screens.rs), [`legacy-src/game/mod.rs`](../../legacy-src/game/mod.rs).

## Thứ tự

Sau [[Board/31 - Reset nhân vật và camera khi chơi lại|thẻ 31]], [[Board/33 - Báo kết thúc lượt khi đụng xe|thẻ 33]].
