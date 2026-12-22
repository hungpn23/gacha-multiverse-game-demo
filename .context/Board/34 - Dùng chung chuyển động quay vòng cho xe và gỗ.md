---
status: To Do
milestone: 5
phase: rewrite
---
# 34 - Dùng chung chuyển động quay vòng cho xe và gỗ

## Mục đích

Đưa gỗ trôi vào cảnh thử và dùng chung quy luật quay vòng với xe.

## Phạm vi

Giữ seed riêng của sông, khoảng cách, kích thước gỗ, pha xuất phát, hướng và tốc độ trong cùng hàng. Dùng chung cập nhật quay vòng khi xe và gỗ có cùng quy luật. Thẻ 35 xử lý Player đứng trên gỗ.

Gỗ trôi và quay vòng trong cả `Menu`, `Playing` và `GameOver`.

## Kiểm tra trong game

Chạy `cargo run`. Kiểm tra gỗ tiếp tục trôi khi bắt đầu lượt và khi vào màn kết thúc lượt. Quan sát xe và gỗ qua cả hai mép quay vòng. Trật tự và khoảng cách trên từng hàng giữ đúng khi các vật thể xuất hiện lại.

## Đối chiếu

[`legacy-src/scene/traffic.rs`](../../legacy-src/scene/traffic.rs), [`legacy-src/scene/river.rs`](../../legacy-src/scene/river.rs).

## Thứ tự

Sau [[Board/32 - Cho một xe chạy vòng trên hàng đường|thẻ 32]].
