---
status: To Do
milestone: 2
---
# 31 - Reset nhân vật và camera khi chơi lại

## Mục đích

Bắt đầu được lượt mới từ cùng mốc xuất phát sau khi kết thúc một lượt.

## Phạm vi

`GamePlugin` chấp nhận `RunRequest::Start` từ `GameOver`. `PlayerPlugin` và `CameraPlugin` đăng ký system riêng trong `OnEnter(Playing)`. Player đưa `Transform` về giá trị xuất phát và gỡ các component `ActiveHop` và `PendingHopDirection` nếu còn trên entity. Camera khôi phục vị trí nhìn, đích bám và mốc hàng xa nhất. Giữ lại cảnh tĩnh để kiểm tra cùng một mốc.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Bấm `Enter`, nhảy tới hàng kế tiếp rồi bấm `K`. Bấm `Enter` lần nữa và thấy log `Playing`. Camera trở về góc xuất phát, `P` báo tâm khối `(0, 0.5, 0)` và `W` bắt đầu được cú nhảy mới.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/30 - Kết thúc lượt bằng yêu cầu debug|thẻ 30]] trước. Xem [[Requirements#6. Trạng thái game và UI|quy tắc chuyển trạng thái và reset lượt]].
