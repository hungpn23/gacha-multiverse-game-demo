---
status: To Do
milestone: 6
---
# 39 - Nối nút bắt đầu và chơi lại với GamePlugin

## Mục đích

Kiểm tra UI có thể điều khiển một lượt chơi thông qua cùng kiểu yêu cầu đã dùng ở phần debug.

## Phạm vi

`UiPlugin` tạo nút Bắt đầu ở `Menu` và nút Chơi lại ở `GameOver`, rồi dọn nút khi rời trạng thái tương ứng. Khi bấm nút, UI gửi `RunRequest::Start`. `GamePlugin` nhận và quyết định chuyển trạng thái. Player và camera chạy các bước reset đã đăng ký ở `OnEnter(Playing)`.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc với `DebugPlugin` tạm bỏ khỏi phần lắp app. Bấm Bắt đầu và nhảy được. Để xe chạm nhân vật, kiểm tra nút Chơi lại xuất hiện. Bấm Chơi lại và kiểm tra nút biến mất, nhân vật và camera về mốc xuất phát, `W` bắt đầu được cú nhảy mới.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/31 - Reset nhân vật và camera khi chơi lại|thẻ 31]] và [[Board/33 - Báo kết thúc lượt khi đụng xe|thẻ 33]] trước. Xem [[Knowledge/Bevy/Message|gửi yêu cầu giữa các system]] và [[Knowledge/Bevy/Game state|xử lý khi vào hoặc rời trạng thái]].
