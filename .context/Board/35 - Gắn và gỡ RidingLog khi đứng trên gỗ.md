---
status: To Do
milestone: 5
---
# 35 - Gắn và gỡ RidingLog khi đứng trên gỗ

## Mục đích

Kiểm tra liên kết với khúc gỗ tồn tại theo thời gian nhân vật được chở.

## Phạm vi

- Đặt `RidingLog` thành component riêng của nhân vật và chỉ lưu ID khúc gỗ đang chở. System phần sông trong `WorldPlugin` tìm gỗ đỡ khi nhân vật đã đáp, rồi gắn `RidingLog`. Phần sông đọc qua dữ liệu `Player` xem nhân vật còn đang nhảy hay đã đáp. Trong `PlaySet::Carry`, phần sông cập nhật X của nhân vật từ `WrapMovement` của gỗ. Giữ ô logic ở lần đáp gần nhất.
- `PlayerPlugin` gỡ `RidingLog` khi chấp nhận cú nhảy và khi reset lượt. `WorldPlugin` gỡ liên kết nếu gỗ không còn đỡ. `GamePlugin` xếp `Carry` sau `Movement` và trước kiểm tra va chạm. Kiểm tra việc gắn hoặc gỡ qua `Commands` đã được áp dụng trước bước cần đọc trong cùng lượt. `DebugPlugin` thêm ID gỗ hoặc giá trị trống vào log `F2`.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc và bấm `Enter`. Nhảy lên gỗ, bấm `F2` thấy ID gỗ và X của nhân vật đổi theo gỗ. Nhảy từ gỗ lên bờ an toàn rồi bấm `F2` để kiểm tra liên kết đã mất. Bắt đầu lại khi đang đứng trên gỗ bằng `K` rồi `Enter` và kiểm tra ID cũ không còn trong log.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/34 - Dùng chung chuyển động quay vòng cho xe và gỗ|thẻ 34]] trước. Xem [[Knowledge/Bevy/Commands|thời điểm thay đổi cấu trúc được áp dụng]] và [[Knowledge/Bevy/SystemSet|thứ tự nhóm system]].
