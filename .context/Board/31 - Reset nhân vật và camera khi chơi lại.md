---
status: To Do
milestone: 3
phase: rewrite
---
# 31 - Reset nhân vật và camera khi chơi lại

## Mục đích

Chơi lại bằng R hoặc Enter và trở về cùng trạng thái xuất phát như bản cũ.

## Phạm vi

Giữ R và Enter ở `GameOver`. Player và camera tự reset khi bắt đầu lượt mới. Khôi phục vị trí, scale, trạng thái nhảy và hướng chờ của Player cùng vị trí, mốc bám và tốc độ camera. Dọn liên kết gỗ, world, điểm và coin ở các thẻ sở hữu chúng khi các phần đó được đưa vào.

## Kiểm tra trong game

Chạy `cargo run`. Nhảy khỏi điểm xuất phát, kết thúc lượt bằng K, rồi chơi lại. Thử riêng R và Enter. Player và camera về điểm gốc, hướng chờ cũ không gây ra cú nhảy mới.

## Đối chiếu

[`legacy-src/player.rs`](../../legacy-src/player.rs), [`legacy-src/camera.rs`](../../legacy-src/camera.rs), [`legacy-src/game/screens.rs`](../../legacy-src/game/screens.rs).

## Thứ tự

Sau [[Board/30 - Kết thúc lượt bằng yêu cầu debug|thẻ 30]].
