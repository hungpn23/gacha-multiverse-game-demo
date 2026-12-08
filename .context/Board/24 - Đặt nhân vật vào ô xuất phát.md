---
status: To Do
milestone: 2
---
# 24 - Đặt nhân vật vào ô xuất phát

## Mục đích

Thấy nhân vật ở một ô xác định và có dữ liệu vị trí cho những thẻ điều khiển.

## Phạm vi

- `PlayerPlugin` tạo nhân vật mẫu ở cột 0, hàng 0. Gom `Player`, `GridPosition` và phần dựng hình có `Transform` trong `PlayerBundle` nội bộ để lúc tạo nhân vật gắn dữ liệu lên cùng entity. Bỏ khối đánh dấu trong phần dựng cảnh của world.
- `Player` dùng để nhận diện nhân vật. `GridPosition` giữ ô logic. `PlayerPlugin` sở hữu việc ghi tọa độ ô. Khi thẻ 25 cần đọc, cho `debug` truy cập `Player` và `GridPosition` qua `player/mod.rs`, chỉ mở quyền đọc tọa độ ô. Giữ system tạo nhân vật trong `player/systems.rs` với `pub(super)`.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Nhân vật xuất hiện đúng một lần ở ô giữa hàng xuất phát, với chân tiếp xúc mặt sàn.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/23 - Dựng vài hàng cỏ tĩnh và bóng đổ|thẻ 23]] trước. Xem [[Knowledge/Bevy/Bundle|gom dữ liệu khi tạo entity]] và [[Knowledge/Bevy/Component design|thiết kế component]].
