---
status: To Do
milestone: 2
---
# 26 - Nhảy một ô bằng WASD

## Mục đích

Quan sát một cú nhảy trọn vẹn và kiểm tra ô được ghi nhận khi đáp.

## Phạm vi

`PlayerPlugin` xử lý một hướng từ WASD khi nhân vật đang đứng. Giữ `active_hop` trong phần dữ liệu nội bộ của player. Cập nhật `Transform` trong cú nhảy, rồi ghi ô đích vào `GridPosition` khi đáp. Đặt thời lượng và độ cao trong `player/config.rs`.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Từ ô xuất phát, bấm `W` một lần và quan sát nhân vật nhấc lên rồi đáp xuống hàng kế tiếp. Dùng `F2` để kiểm tra `Transform` đã đổi giữa cú nhảy, trong khi ô logic vẫn là `(0, 0)`. Sau khi đáp, `F2` báo `(0, −1)`. Có thể tăng tạm thời lượng nhảy trong `player/config.rs` để dễ quan sát trước khi đáp.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/25 - In vị trí nhân vật bằng DebugPlugin|thẻ 25]] trước.
