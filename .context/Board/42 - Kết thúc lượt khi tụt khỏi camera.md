---
status: To Do
milestone: 6
phase: rewrite
---
# 42 - Kết thúc lượt khi tụt khỏi camera

## Mục đích

Khôi phục tự cuộn theo cấu hình và kết thúc lượt khi lọt khỏi mép dưới.

## Phạm vi

Giữ cơ chế tăng tốc camera và mốc cuộn của bản cũ. Mặc định tốc độ và gia tốc đều bằng 0 theo cấu hình đang chạy. Dùng chung phép chiếu của thẻ 38 để kiểm tra mép dưới cho Player. Vượt mép dưới kết thúc lượt dù Player có đang đứng trên gỗ hay không.

## Kiểm tra trong game

Chạy `cargo run`. Với cấu hình mặc định, đứng yên ở vị trí an toàn không làm camera tự cuộn. Đi lùi đủ xa để kiểm tra mép dưới. Dùng tốc độ dương trong phép kiểm tra riêng để xác nhận cơ chế tự tiến.

## Đối chiếu

[`legacy-src/config.rs`](../../legacy-src/config.rs), [`legacy-src/camera.rs`](../../legacy-src/camera.rs), [`legacy-src/game/mod.rs`](../../legacy-src/game/mod.rs).

## Thứ tự

Sau [[Board/38 - Báo thua khi gỗ chở qua mép ngang|thẻ 38]], [[Board/40 - Sinh và dọn bản đồ theo seed|thẻ 40]].
