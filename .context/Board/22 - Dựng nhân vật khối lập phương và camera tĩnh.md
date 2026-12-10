---
status: Done
milestone: 1
---
# 22 - Dựng nhân vật khối lập phương và camera tĩnh

## Mục đích

Thấy nhân vật mẫu trong cửa sổ game và xác định kích thước làm mốc trước khi dựng bản đồ.

## Phạm vi

- `PlayerPlugin` tạo đúng một nhân vật có hình khối lập phương, mỗi cạnh dài `1.0` đơn vị thế giới. Quy ước `1` đơn vị là `1 m` trong game, nên thể tích của khối là `1 m³`.
- Đặt tâm khối tại `(0.0, 0.5, 0.0)` theo thứ tự `(X, Y, Z)`. Đáy khối ở `Y = 0`, là cao độ mặt sàn dùng ở thẻ kế tiếp.
- `CameraPlugin` trong `camera/mod.rs` đăng ký system tạo camera trực giao từ `camera/systems.rs`. System đọc thông số góc nhìn từ `camera/config.rs`.
- Hai plugin tự khởi tạo phần của mình trong `Startup`.

## Ranh giới

`main.rs` lắp plugin. Mỗi plugin đăng ký system của mình. Đặt `pub(super)` trên từng system trong module con của tính năng để plugin cha đăng ký được. Chỉ mở kiểu và dữ liệu mà bên khác thực sự cần dùng. Áp dụng quy ước này cho các thẻ viết lại tiếp theo.

## Kết quả

Code đã có khối nhân vật mẫu và camera tĩnh. Góc nhìn hiện tại đã được chấp nhận để chuyển sang dựng lưới.

## Thứ tự và yêu cầu liên quan

Đây là thẻ đầu tiên của bản viết lại. Xem [[Requirements#7. Cấu trúc dự án đề xuất|phạm vi của system và cấu hình]].

Phần khởi tạo `CameraRig` thuộc [[Board/28 - Cho camera bám hàng xa nhất|thẻ 28]], khi camera cần lưu hàng xa nhất nhân vật đã tới.
