---
status: To Do
milestone: 4
---
# 33 - Báo kết thúc lượt khi đụng xe

## Mục đích

Đưa một nguồn báo thua từ gameplay vào luồng chuyển trạng thái đã hoạt động qua phím debug.

## Phạm vi

- `WorldPlugin` đọc hàng của nhân vật và vị trí xe, rồi so khoảng theo trục X khi cùng hàng. Đăng ký nhóm kiểm tra va chạm sau cập nhật vị trí. `game/schedule.rs` giữ thứ tự của nhóm.
- System va chạm gửi `RunRequest::End`. `GamePlugin` xử lý yêu cầu qua luồng đã có và chốt sau nhóm kiểm tra. Phần va chạm chỉ đọc dữ liệu nhân vật và phương tiện ở mốc này.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Bấm `Enter` và đứng ở hàng cỏ khi xe đi ngang cùng cột X. Lượt vẫn tiếp tục. Nhảy sang đường và để xe chạm nhân vật. Terminal ghi `GameOver` một lần và xe dừng, với thao tác chơi không cần phím `K`.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/32 - Cho một xe chạy vòng trên hàng đường|thẻ 32]] trước. Xem [[Board/30 - Kết thúc lượt bằng yêu cầu debug|luồng nhận End đã có]].
