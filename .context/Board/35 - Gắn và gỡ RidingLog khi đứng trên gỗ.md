---
status: To Do
milestone: 5
---
# 35 - Gắn và gỡ RidingLog khi đứng trên gỗ

## Mục đích

Kiểm tra liên kết với khúc gỗ tồn tại theo thời gian nhân vật được chở.

## Phạm vi

- Đặt `RidingLog` thành component riêng trên entity nhân vật, chỉ lưu ID khúc gỗ đang chở. System phần sông trong `WorldPlugin` kiểm tra sự hiện diện của `ActiveHop` để biết nhân vật còn đang nhảy. Khi nhân vật đã đáp và có gỗ đỡ, system gắn hoặc cập nhật `RidingLog` với ID khúc gỗ đó. Trong `PlaySet::Carry`, phần sông cập nhật `Transform.translation.x` của nhân vật từ `WrapMovement` của gỗ.
- `PlayerPlugin` gỡ `RidingLog` khi chấp nhận cú nhảy và khi reset lượt. `WorldPlugin` gỡ liên kết nếu gỗ không còn đỡ. `GamePlugin` xếp `Carry` sau `Movement` và trước kiểm tra va chạm. Bảo đảm thay đổi `ActiveHop` từ `Movement` đã được áp dụng trước khi `Carry` đọc, và thay đổi `RidingLog` đã được áp dụng trước bước cần đọc trong cùng lượt. `DebugPlugin` thêm ID gỗ hoặc giá trị trống vào log `P`.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc và bấm `Enter`. Nhảy lên gỗ, bấm `P` thấy ID gỗ và X của nhân vật đổi theo gỗ. Nhảy từ gỗ lên bờ an toàn rồi bấm `P` để kiểm tra liên kết đã mất. Bắt đầu lại khi đang đứng trên gỗ bằng `K` rồi `Enter` và kiểm tra ID cũ không còn trong log.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/34 - Dùng chung chuyển động quay vòng cho xe và gỗ|thẻ 34]] trước. Xem [[Requirements#7. Cấu trúc dự án đề xuất|thứ tự nhóm system]].
