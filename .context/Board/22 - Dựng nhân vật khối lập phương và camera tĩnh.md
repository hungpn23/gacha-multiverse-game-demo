---
status: Done
milestone: 1
phase: rewrite
---
# 22 - Dựng nhân vật khối lập phương và camera tĩnh

## Mục đích

Dùng khối thử và camera tĩnh để kiểm tra cách lắp các plugin trong `src`.

## Phạm vi

Camera trực giao giữ góc, tầm nhìn và đích ban đầu của bản cũ. `PlayerPlugin` và `CameraPlugin` tự khởi tạo trong `Startup`. Khối thử là mốc dựng cảnh. Thẻ 24 đưa ngoại hình thật của Player về `src`, thẻ 28 đưa hành vi camera vào.

## Kết quả

Đã có khối thử và camera tĩnh. Góc nhìn tĩnh đã được chấp nhận để tiếp tục dựng lưới.

## Đối chiếu

[`legacy-src/main.rs`](../../legacy-src/main.rs), [`legacy-src/camera.rs`](../../legacy-src/camera.rs).
