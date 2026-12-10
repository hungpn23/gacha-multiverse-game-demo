---
status: To Do
milestone: 2
---
# 25 - In vị trí nhân vật bằng DebugPlugin

## Mục đích

Đọc được tọa độ tâm khối trong terminal khi cần đối chiếu.

## Phạm vi

Định nghĩa `DebugPlugin` trong `src/debug/mod.rs` và lắp plugin ở `main.rs` cho phiên phát triển. Đặt system đọc vị trí trong `src/debug/systems.rs` với `pub(super)` để giới hạn quyền truy cập trong `debug`. Mỗi lần vừa nhấn `P`, system dùng `Player` để chọn đúng một nhân vật và in X, Y, Z từ `Transform.translation`.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Bấm `P` trong cửa sổ game và thấy đúng một dòng in tâm khối `(0, 0.5, 0)`. Giữ phím để kiểm tra log không lặp. Chạy lại với `DebugPlugin` tạm bỏ khỏi phần lắp app. Nhân vật vẫn xuất hiện đúng chỗ và phím `P` không phát sinh log vị trí.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/24 - Đặt nhân vật ở tâm ô xuất phát|thẻ 24]] trước.
