---
status: To Do
milestone: 1
---
# 22 - Dựng camera tĩnh cho bản viết lại

## Mục đích

Có góc nhìn cố định để kiểm tra cảnh đầu tiên của bản viết lại.

## Phạm vi

- `CameraPlugin` trong `camera/mod.rs` đăng ký system tạo camera trực giao từ `camera/systems.rs`. `CameraRig` là resource của camera và lấy góc cùng độ rộng vùng nhìn mặc định từ `camera/config.rs`.
- Dùng một `WorldPlugin` tối thiểu để dựng khối tham chiếu tại điểm xuất phát. Hai plugin tự khởi tạo phần của mình trong `Startup` và chưa cần trao đổi dữ liệu.

## Ranh giới cần kiểm tra

`main.rs` lắp plugin. Mỗi plugin đăng ký system của mình. Đặt `pub(super)` trên từng system trong module con của tính năng để plugin cha đăng ký được. Chỉ mở kiểu và dữ liệu mà bên khác thực sự cần dùng. Áp dụng quy ước này cho các thẻ viết lại tiếp theo.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Cửa sổ hiện rõ mặt trên và mặt bên của khối từ góc chếch. Đổi tỉ lệ cửa sổ và kiểm tra bề rộng vùng nhìn theo đơn vị thế giới được giữ.

## Thứ tự và yêu cầu liên quan

Đây là thẻ đầu tiên của bản viết lại. Xem [[Codebase/Decisions/Tổ chức tính năng và điều phối game#Phạm vi của system và cấu hình|phạm vi của system và cấu hình]], [[Knowledge/Rust/pub(super)|pub(super)]] và [[Knowledge/Bevy/OrthographicProjection|phép chiếu trực giao]].
