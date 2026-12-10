---
status: To Do
milestone: 2
---
# 26 - Nhảy một ô bằng WASD

## Mục đích

Quan sát một cú nhảy trọn vẹn và kiểm tra tâm khối đáp đúng ô liền kề.

## Phạm vi

- Trong `player/components.rs`, dùng `Player` làm dấu nhận diện nhân vật. Khai báo `ActiveHop` là component riêng, giữ điểm đầu, điểm đáp và số giây đã trôi qua của cùng một cú nhảy. Lúc xuất phát, nhân vật đứng trên sàn và chưa có `ActiveHop`.
- Trong `player/systems.rs`, khi vừa nhấn W và nhân vật chưa có `ActiveHop`, lấy điểm đầu từ `Transform.translation`. Tính điểm đáp lệch đúng một cạnh ô theo `−Z`, với kích thước do `world/mod.rs` cung cấp và `Y = 0.5`. Dùng `Commands` gắn `ActiveHop` lên chính entity nhân vật.
- Khi có `ActiveHop`, mỗi lượt cập nhật cộng thời gian rồi dùng điểm đầu và điểm đáp để nội suy XZ và nâng hạ Y theo đường parabol. Đặt thời lượng và độ cao trong `player/config.rs`. Khi đáp, đặt `Transform.translation` đúng điểm đáp rồi gỡ `ActiveHop`. Khi W đã đạt, dùng chung cách nhảy cho A theo `−X`, S theo `+Z` và D theo `+X`.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Bấm `P` trước cú nhảy để thấy `(0, 0.5, 0)`. Bấm `W` một lần rồi dùng `P` giữa cú để thấy Y lớn hơn `0.5` và Z nằm giữa `0` và `−1`. Sau khi đáp, `P` báo `(0, 0.5, −1)` với ô cạnh `1 m`. Có thể tăng tạm thời lượng nhảy để dễ lấy log giữa cú. Giữ W để kiểm tra chỉ có một cú nhảy, rồi nhả và bấm lại sau khi đáp để kiểm tra có thể bắt đầu cú mới. Sau khi W đạt, kiểm tra A, S và D cũng dịch đúng một cạnh ô theo từng hướng.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/25 - In vị trí nhân vật bằng DebugPlugin|thẻ 25]] trước. Xem [[Requirements#4. Người chơi|yêu cầu về di chuyển của nhân vật]].
