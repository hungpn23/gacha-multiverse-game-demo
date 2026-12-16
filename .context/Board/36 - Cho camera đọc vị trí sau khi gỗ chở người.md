---
status: To Do
milestone: 5
phase: rewrite
---
# 36 - Cho camera đọc vị trí sau khi gỗ chở người

## Mục đích

Giữ bám ngang theo vị trí mới nhất khi Player được gỗ chở.

## Phạm vi

Trong `Update`, cho camera đọc X sau khi bước chở ghi vào `Transform.translation` và đọc Z từ hàng đã đáp. Dùng quan hệ thứ tự giữa các system để kết quả không phụ thuộc thứ tự đăng ký plugin.

## Kiểm tra trong game

Chạy `cargo run`. Đứng trên gỗ đang trôi, kiểm tra camera theo Player theo chiều ngang. Nếu cần, đối chiếu X của Player và X đích mà camera đọc trong cùng frame qua log.

## Đối chiếu

[`legacy-src/camera.rs`](../../legacy-src/camera.rs), [`legacy-src/scene/river.rs`](../../legacy-src/scene/river.rs).

## Thứ tự

Sau [[Board/28 - Cho camera bám hàng xa nhất|thẻ 28]], [[Board/35 - Gắn và gỡ RidingLog khi đứng trên gỗ|thẻ 35]].
