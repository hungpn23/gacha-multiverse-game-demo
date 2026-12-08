---
status: To Do
milestone: 4
---
# 32 - Cho một xe chạy vòng trên hàng đường

## Mục đích

Kiểm tra chuyển động quay vòng của xe trên một hàng cố định.

## Phạm vi

`WorldPlugin` tạo một hàng đường và một `Vehicle` mẫu trong `world/traffic.rs`. System của world cập nhật `Transform` của xe trong `PlaySet::Movement`. Lấy tốc độ và mép quay vòng từ cấu hình của world. Thêm va chạm ở thẻ 33.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Xe đứng yên khi log báo `Menu`. Bấm `Enter`, kiểm tra xe chạy dọc hàng đường, vượt mép và xuất hiện lại ở mép đối diện.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/31 - Reset nhân vật và camera khi chơi lại|thẻ 31]] trước. Xem [[Requirements#5. Chướng ngại và va chạm|yêu cầu chuyển động của xe]].
