---
status: To Do
milestone: 1
phase: rewrite
---
# 23 - Dựng bản đồ lưới ô vuông

## Mục đích

Có cảnh thử để đối chiếu kích thước ô, mặt đất và góc chiếu sáng trước khi đưa hệ thống sinh hàng vào.

## Phạm vi

Giữ lưới thử `1 m × 1 m` trên XZ, mặt trên ở Y = 0, ô xuất phát tại X = Z = 0. Đưa đèn, bóng, màu nền, ambient và vật liệu mờ của bản cũ về `WorldPlugin`. Dùng hai màu cỏ để dễ đọc lưới khi kiểm tra. Thẻ 40 thay lưới cố định bằng hàng sinh theo seed và màu xen kẽ theo hàng như bản cũ.

## Kiểm tra trong game

Chạy `cargo run`. Kiểm tra ô tiếp giáp nhau, mặt đất phẳng, bóng đổ và cảnh giữ cùng góc sáng, màu nền với bản cũ.

## Đối chiếu

[`legacy-src/scene/visuals.rs`](../../legacy-src/scene/visuals.rs), [`legacy-src/scene/mod.rs`](../../legacy-src/scene/mod.rs).

## Thứ tự

Sau [[Board/22 - Dựng nhân vật khối lập phương và camera tĩnh|thẻ 22]].
