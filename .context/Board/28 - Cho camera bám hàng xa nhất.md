---
status: To Do
milestone: 2
---
# 28 - Cho camera bám hàng xa nhất

## Mục đích

Quan sát camera tiến theo hàng xa nhất mà nhân vật đã tới.

## Phạm vi

- Khai báo resource `CameraRig` cạnh `CameraPlugin` trong `camera/mod.rs` và khởi tạo trong plugin. Lấy thông số góc nhìn, bề rộng vùng nhìn và hệ số bám từ `camera/config.rs`. Dùng thông số của `CameraRig` để dựng camera, đồng thời dùng resource này để lưu hàng xa nhất nhân vật đã tới.
- Sau bước di chuyển, `CameraPlugin` chỉ xét mốc hàng mới khi entity nhân vật đã hết `ActiveHop`. Dùng kích thước ô do world cung cấp để đổi `Transform.translation.z` sang chỉ số hàng. Cập nhật hàng xa nhất trong `CameraRig` khi nhân vật đáp xa hơn mốc đã ghi.
- `GamePlugin` khai báo thứ tự `PlaySet::Movement` → `PlaySet::Camera` trong `Update`, ở `game/schedule.rs`. Player và camera tự gắn system của mình vào nhóm tương ứng. Bảo đảm lệnh gỡ `ActiveHop` đã được áp dụng trước khi camera đọc ở lượt nhân vật đáp. Thêm điều kiện trạng thái ở thẻ 29.
- Dùng hướng nhảy chờ ở lượt cập nhật kế tiếp theo [[Board/27 - Giữ một lệnh nhảy chờ|thẻ 27]] để camera có thể đọc điểm đáp của cú vừa xong.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Bấm `W` và kiểm tra đích bám của camera nhận hàng mới ngay ở lượt `Update` nhân vật đáp. Có thể ghi log tạm lúc chốt điểm đáp và lúc đổi đích bám để đối chiếu. Bấm `S` để lùi một hàng và kiểm tra camera giữ mốc xa nhất. Đổi tạm thứ tự đăng ký `CameraPlugin` và `PlayerPlugin` trong `main.rs`, chạy lại và kiểm tra cùng kết quả.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/26 - Nhảy một ô bằng WASD|thẻ 26]] trước. Xem [[Requirements#7. Cấu trúc dự án đề xuất|cách khai báo thứ tự giữa các plugin]].
