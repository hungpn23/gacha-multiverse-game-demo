---
status: To Do
milestone: 5
---
# 34 - Dùng chung chuyển động quay vòng cho xe và gỗ

## Mục đích

Tái sử dụng quy tắc quay vòng khi đã có xe và gỗ cùng cần hành vi đó.

## Phạm vi

Thêm một hàng sông cố định và một khúc gỗ. Tách dữ liệu tốc độ theo X và mép quay vòng thành `WrapMovement { speed_x, half_width }` cho cả xe và gỗ. `WorldPlugin` đăng ký một system từ `world/movement.rs` vào `PlaySet::Movement` để xử lý cả hai. `world/traffic.rs` và `world/river.rs` tạo đối tượng và gắn dữ liệu chuyển động tương ứng. `Vehicle` vẫn nhận diện đối tượng để kiểm tra va chạm.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Bấm `Enter`. Quan sát xe và gỗ chạy theo tốc độ riêng rồi xuất hiện lại ở mép đối diện. Kiểm tra va chạm xe vẫn kết thúc lượt như thẻ 33.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/33 - Báo kết thúc lượt khi đụng xe|thẻ 33]] trước. Xem [[Codebase/Decisions/Tổ chức tính năng và điều phối game#Dữ liệu của nhân vật và chuyển động dùng chung|quyết định về chuyển động dùng chung]].
