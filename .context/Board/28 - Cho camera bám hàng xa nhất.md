---
status: To Do
milestone: 2
---
# 28 - Cho camera bám hàng xa nhất

## Mục đích

Quan sát camera tiến theo hàng xa nhất mà nhân vật đã tới.

## Phạm vi

- `PlayerPlugin` ghi `GridPosition` khi đáp. `CameraPlugin` đọc hàng qua `Query`, cập nhật hàng xa nhất trong `CameraRig` và chỉ ghi dữ liệu camera. Giữ thông số bám trong `camera/config.rs`.
- `GamePlugin` khai báo thứ tự `PlaySet::Movement` → `PlaySet::Camera` trong `Update`, ở `game/schedule.rs`. Player và camera tự gắn system của mình vào nhóm tương ứng. Phần đăng ký chỉ tham chiếu tên nhóm khi cần thứ tự giữa hai tính năng. Thêm điều kiện trạng thái ở thẻ 29.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Bấm `W` và kiểm tra đích bám của camera nhận hàng mới ngay ở lượt `Update` nhân vật đáp. Có thể ghi log tạm ở chỗ đổi ô và chỗ đổi đích bám để đối chiếu. Bấm `S` để lùi một hàng và kiểm tra camera giữ mốc xa nhất. Đổi tạm thứ tự đăng ký `CameraPlugin` và `PlayerPlugin` trong `main.rs`, chạy lại và kiểm tra cùng kết quả.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/26 - Nhảy một ô bằng WASD|thẻ 26]] trước. Xem [[Knowledge/Bevy/SystemSet|thứ tự system theo nhóm]] và [[Codebase/Decisions/Tổ chức tính năng và điều phối game#Phối hợp giữa các plugin|cách các plugin đọc dữ liệu và khai báo thứ tự]].
