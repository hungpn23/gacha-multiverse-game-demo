---
status: To Do
milestone: 2
---
# 29 - Bắt đầu lượt chơi bằng yêu cầu Start

## Mục đích

Kiểm tra điều kiện bắt đầu lượt trước khi dựng màn menu.

## Phạm vi

- `GamePlugin` khởi tạo `GameState` ở `Menu` và đăng ký `RunRequest` làm `Message`. `DebugPlugin` nhận phím `Enter` và gửi `RunRequest::Start`.
- System của `GamePlugin` trong `game/flow.rs` đọc yêu cầu, chấp nhận `Start` từ `Menu` và là nơi duy nhất ghi `NextState<GameState>`. `GamePlugin` cấu hình nhóm di chuyển và nhóm bám theo nhân vật chỉ chạy trong `Playing`.
- `DebugPlugin` tự đăng ký log khi vào `Menu` hoặc `Playing`. Phần gửi yêu cầu và phần quan sát trạng thái dùng kiểu `RunRequest` và `GameState` mà `game` mở ra.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Thấy log `Menu` và nhân vật đứng yên khi bấm `W`. Bấm `Enter`, thấy log chuyển sang `Playing`, rồi bấm `W` để xác nhận nhân vật nhảy được. Bấm `Enter` lần nữa trong `Playing` và kiểm tra không bắt đầu thêm lượt.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/25 - In vị trí nhân vật bằng DebugPlugin|thẻ 25]] và [[Board/28 - Cho camera bám hàng xa nhất|thẻ 28]] trước. [[Knowledge/Bevy/Game state|Game state]] [[Knowledge/Bevy/Message|Message]]
