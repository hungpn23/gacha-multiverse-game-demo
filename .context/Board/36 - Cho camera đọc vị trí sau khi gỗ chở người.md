---
status: To Do
milestone: 5
---
# 36 - Cho camera đọc vị trí sau khi gỗ chở người

## Mục đích

Kiểm tra camera đọc đúng X của nhân vật ngay ở lượt cập nhật được gỗ chở.

## Phạm vi

`CameraPlugin` lấy X từ `Transform` của nhân vật và giữ cách tính mốc hàng từ `GridPosition`. `GamePlugin` khai báo `Movement` → `Carry` → `Camera` trong cùng `Update`. `WorldPlugin` ghi X của nhân vật ở `Carry`. Camera đọc vị trí qua dữ liệu nhân vật và chỉ ghi đích bám của mình.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Khi đứng trên gỗ đang trôi, đối chiếu log tạm của hai nhóm trong cùng lượt `Update`. X mà camera dùng để tính đích bám bằng X mới được ghi ở `Carry`. Đổi tạm thứ tự lắp `WorldPlugin` và `CameraPlugin`, chạy lại và kiểm tra cùng kết quả.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/35 - Gắn và gỡ RidingLog khi đứng trên gỗ|thẻ 35]] trước. Xem [[Knowledge/Bevy/SystemSet|ví dụ Carry chạy trước Camera]].
