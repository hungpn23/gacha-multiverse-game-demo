---
status: To Do
milestone: 2
---
# 30 - Kết thúc lượt bằng yêu cầu debug

## Mục đích

Kiểm tra đường kết thúc lượt trước khi nối va chạm.

## Phạm vi

`DebugPlugin` dùng phím `K` để gửi `RunRequest::End` trong `Playing`. System nhận đã có của `GamePlugin` chấp nhận `End` từ `Playing` và ghi trạng thái kế tiếp là `GameOver`. `DebugPlugin` tự đăng ký log khi vào `GameOver`.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Bấm `K` ở `Menu` và kiểm tra game vẫn ở `Menu`. Bấm `Enter` rồi nhảy một ô. Bấm `K` và thấy log `GameOver` xuất hiện một lần. Bấm `W` rồi `F2` để xác nhận ô của nhân vật vẫn giữ giá trị lúc kết thúc lượt.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/29 - Bắt đầu lượt chơi bằng yêu cầu Start|thẻ 29]] trước.
