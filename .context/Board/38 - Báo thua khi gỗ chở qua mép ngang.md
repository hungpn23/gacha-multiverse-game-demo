---
status: To Do
milestone: 5
---
# 38 - Báo thua khi gỗ chở qua mép ngang

## Mục đích

Kiểm tra `GamePlugin` xử lý được cả yêu cầu từ va chạm trong `Update` và yêu cầu từ camera ở bước sau.

## Phạm vi

- `CameraPlugin` đọc `RidingLog` và dùng `world_to_ndc()` để kiểm tra mép ngang khi nhân vật đang được gỗ chở. Khi vượt mép, camera gửi `RunRequest::End`.
- Gắn system của camera vào nhóm kiểm tra mép trong `PostUpdate`, sau khi Bevy cập nhật vị trí thế giới và thông số phép chiếu. `GamePlugin` khai báo nhóm và xếp system nhận yêu cầu đã có chạy sau nhóm đó trong cùng `PostUpdate`. System này xử lý cả yêu cầu từ xe lẫn camera.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Dùng góc nhìn đủ hẹp để gỗ chở nhân vật qua mép màn hình trước khi quay vòng. Kiểm tra vượt mép ngang khi có `RidingLog` thì thấy log `GameOver`. Lặp lại với va chạm xe để kiểm tra yêu cầu gửi trong `Update` vẫn kết thúc lượt.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/36 - Cho camera đọc vị trí sau khi gỗ chở người|thẻ 36]] trước. Xem [[Knowledge/Bevy/world_to_ndc|tọa độ so với mép màn hình]] và [[Codebase/Decisions/Tổ chức tính năng và điều phối game#Ai điều phối trạng thái|thời điểm chốt yêu cầu]].
