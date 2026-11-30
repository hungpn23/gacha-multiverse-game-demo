---
type: map
tags:
  - domain/bevy
---
# Kiến thức nền Bevy

Các khái niệm dưới đây là phần tổng quan để bắt đầu đọc code. Việc có ghi chú không thể hiện mức độ ông đã nắm kiến thức.

- **App**: đối tượng quản lý ứng dụng, gồm world, schedule và cấu hình plugin.
- **World**: nơi quản lý entity, component và resource.
- **Entity**: một định danh cho đối tượng trong world; entity có thể được gắn nhiều component.
- **Component**: dữ liệu hoặc dấu hiệu gắn với entity.
- **Resource**: dữ liệu dùng chung trong world, được truy cập theo type.
- **System**: function được đăng ký để chạy; Bevy cung cấp các tham số system tương ứng.
- **Schedule**: nhóm system chạy ở một giai đoạn nhất định. `Startup` dùng để khởi tạo, `Update` chạy theo các lần cập nhật.
- **Plugin**: đơn vị cấu hình ứng dụng; các plugin mặc định cung cấp các chức năng cơ bản tùy cấu hình.

Đây là giải thích đủ dùng để bắt đầu đọc code, không phải toàn bộ kiến trúc của thư viện.

## Các chủ đề đã ghi chú

- Điều khiển chuột và cửa sổ: [[Knowledge/Bevy/CursorOptions|CursorOptions]], [[Knowledge/Bevy/CursorGrabMode|CursorGrabMode]], [[Knowledge/Bevy/MouseButton|MouseButton]], [[Knowledge/Bevy/Window|Window]] và [[Knowledge/Bevy/PrimaryWindow|PrimaryWindow]].
- Chọn dữ liệu cửa sổ chính: [[Knowledge/Bevy/Single|Single]] và [[Knowledge/Bevy/With|With]].
- Loại kẻ địch khi đọc vị trí nhân vật: [[Knowledge/Bevy/Without|Without]], kết hợp với [[Knowledge/Bevy/With|With]].
- Hướng di chuyển: [[Knowledge/Game-Development/Normalized direction|hướng chuẩn hóa]], [[Knowledge/Bevy/Vec3|Vec3]] và [[Knowledge/Bevy/normalize_or_zero|normalize_or_zero]].
- Thứ tự xử lý chuột và góc nhìn: [[Knowledge/Bevy/before|before]] và [[Knowledge/Bevy/IntoScheduleConfigs|IntoScheduleConfigs]].
- Màu trong cảnh và giá trị mặc định: [[Knowledge/Bevy/Color|Color]] và [[Knowledge/Rust/Default|Default]].
- Nhặt coin và xóa đối tượng: [[Knowledge/Bevy/despawn|despawn]], kết hợp [[Knowledge/Bevy/Commands|Commands]] và [[Knowledge/Bevy/ResMut|ResMut]].
- Thông báo coin được nhặt: [[Knowledge/Bevy/Message|Message]], [[Knowledge/Bevy/MessageWriter|MessageWriter]], [[Knowledge/Bevy/MessageReader|MessageReader]] và [[Knowledge/Bevy/add_message|add_message]].
- Tạo kẻ địch theo chu kỳ: [[Knowledge/Bevy/Timer|Timer]] và [[Knowledge/Bevy/TimerMode|TimerMode]], với [[Knowledge/Rust/Duration|Duration]] cho khoảng thời gian mỗi lượt.
- Điểm và tâm ngắm: [[Knowledge/Bevy/Text|Text]], [[Knowledge/Bevy/Node|Node]], [[Knowledge/Bevy/Val|Val]], [[Knowledge/Bevy/PositionType|PositionType]], [[Knowledge/Bevy/UiRect|UiRect]] và [[Knowledge/Bevy/BackgroundColor|BackgroundColor]].
- Nút bắt đầu trong menu: [[Knowledge/Bevy/Button|Button]], kết hợp bố cục và chữ giao diện.
- Đường bắn: [[Knowledge/Game-Development/Ray casting|đường bắn bằng tia]], [[Knowledge/Bevy/Ray3d|Ray3d]], [[Knowledge/Bevy/Dir3|Dir3]], [[Knowledge/Bevy/MeshRayCast|MeshRayCast]], [[Knowledge/Bevy/MeshRayCastSettings|MeshRayCastSettings]], [[Knowledge/Bevy/RayMeshHit|RayMeshHit]], [[Knowledge/Bevy/RayCastVisibility|RayCastVisibility]] và [[Knowledge/Bevy/RayCastBackfaces|RayCastBackfaces]].
- Dữ liệu hỗ trợ kiểm tra tia: [[Knowledge/Bevy/Aabb|Aabb]], [[Knowledge/Bevy/GlobalTransform|GlobalTransform]] và [[Knowledge/Bevy/Visibility|Visibility]].

## Liên hệ

- [[Knowledge/Bevy/Commands|Commands]]: xếp các thay đổi đối với world để áp dụng sau.
- [[Knowledge/Bevy/ResMut|ResMut]]: cho system quyền sửa một resource đã có.
- [[Knowledge/Bevy/Startup|Startup]] và [[Knowledge/Bevy/Update|Update]]: các giai đoạn thiết lập và cập nhật thường xuyên.
- [[Knowledge/Game-Development/Frame|Frame]]: giải thích khung hình và phân biệt với lượt cập nhật.
- [[Maps/Project map|Project map]]: điểm bắt đầu để duyệt các ghi chú của dự án.
