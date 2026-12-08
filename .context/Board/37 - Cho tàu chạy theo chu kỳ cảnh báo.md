---
status: To Do
milestone: 5
---
# 37 - Cho tàu chạy theo chu kỳ cảnh báo

## Mục đích

Kiểm tra một kiểu chuyển động có nhịp chờ và cảnh báo trên một hàng ray cố định.

## Phạm vi

`WorldPlugin` đăng ký system của tàu trong `PlaySet::Movement`. Phần tàu ở `world/traffic.rs` giữ thời gian chờ, trạng thái đèn và việc tàu chạy qua. Đặt các thông số trong `world/config.rs`. Chu kỳ của tàu do system này điều khiển. Tàu cung cấp dữ liệu `Vehicle` cho phần kiểm tra va chạm đã có khi đang chạy. `WrapMovement` tiếp tục dùng cho xe và gỗ.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Bấm `Enter` và đứng cạnh hàng ray. Quan sát ít nhất hai chu kỳ chờ, đèn nháy và tàu đi qua. Khi đang trên hàng ray, chỉ tàu đang chạy và chạm nhân vật mới gửi yêu cầu kết thúc lượt qua luồng va chạm.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/33 - Báo kết thúc lượt khi đụng xe|thẻ 33]] trước. Xem [[Requirements#5. Chướng ngại và va chạm|thời gian và tốc độ của tàu]].
