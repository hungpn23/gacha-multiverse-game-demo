---
status: To Do
milestone: 2
phase: rewrite
---
# 24 - Đặt nhân vật ở tâm ô xuất phát

## Mục đích

Đưa Player của bản cũ về đúng ô xuất phát và giữ ngoại hình gà khối.

## Phạm vi

Dựng thân, đầu, mỏ và mắt từ các khối hộp con. Entity cha đứng tại điểm gốc trên mặt đất như bản cũ. Giữ vị trí ô logic tách khỏi vị trí đang hiển thị trong cú nhảy hoặc lúc gỗ chở. Thẻ 26 dùng cùng mốc gốc sau khi thay khối thử.

## Kiểm tra trong game

Chạy `cargo run`. So với bản cũ, Player đứng tại cột 0, hàng 0, chân chạm đất và ngoại hình giữ đúng hình, màu và hướng.

## Đối chiếu

[`legacy-src/player.rs`](../../legacy-src/player.rs).

## Thứ tự

Sau [[Board/23 - Dựng bản đồ lưới ô vuông|thẻ 23]].
