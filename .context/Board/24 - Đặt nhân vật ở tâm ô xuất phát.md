---
status: To Do
milestone: 2
---
# 24 - Đặt nhân vật ở tâm ô xuất phát

## Mục đích

Đặt tâm khối đúng vị trí xuất phát trên sàn để làm điểm đầu cho cú nhảy.

## Phạm vi

- Trong `player/systems.rs`, `spawn_player` gắn `Player`, `Mesh3d`, `MeshMaterial3d` và `Transform` lên cùng một entity. Dùng `Player` để nhận diện nhân vật và `Transform.translation` để lưu vị trí.
- Đặt `Transform.translation` ở `(0, 0.5, 0)`. X và Z trùng tâm ô xuất phát. Y bằng nửa chiều cao của khối cạnh `1 m` vì mặt sàn ở `Y = 0`.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Thấy đúng một khối nằm giữa ô xuất phát, đáy chạm mặt sàn. Tọa độ tâm sẽ được đối chiếu qua log ở thẻ 25.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/23 - Dựng bản đồ lưới ô vuông|thẻ 23]] trước.
