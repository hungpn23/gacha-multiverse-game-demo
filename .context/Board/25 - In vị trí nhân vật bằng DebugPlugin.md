---
status: To Do
milestone: 2
---
# 25 - In vị trí nhân vật bằng DebugPlugin

## Mục đích

Đọc được ô logic và vị trí hiển thị trong terminal khi cần đối chiếu.

## Phạm vi

Lắp `DebugPlugin` ở `main.rs` cho phiên phát triển. Đặt system debug trong module `systems` con của `debug.rs` để `pub(super)` giới hạn quyền truy cập trong `debug`. Khi bấm `F2`, system dùng `Player` để tìm nhân vật trong `Query`, chỉ đọc `GridPosition` và `Transform`, rồi ghi một dòng có nhãn riêng cho hai giá trị.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Bấm `F2` trong cửa sổ game. Terminal in một dòng cho mỗi lần bấm, trong đó ô logic có cột 0 và hàng 0. Chạy lại với `DebugPlugin` tạm bỏ khỏi phần lắp app. Nhân vật vẫn xuất hiện đúng chỗ và `F2` không phát sinh log vị trí.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/24 - Đặt nhân vật vào ô xuất phát|thẻ 24]] trước. Xem [[Knowledge/Bevy/DebugPlugin|DebugPlugin]] và [[Knowledge/Bevy/Query|Query]].
