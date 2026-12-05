---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
# Camera

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi dùng

`Camera` là thành phần Bevy lưu thiết lập vùng hiển thị và dữ liệu đã tính từ phép chiếu. Dùng `logical_viewport_rect()` để đọc hình chữ nhật hiển thị theo đơn vị điểm ảnh logic. Dùng `world_to_viewport()` cùng `&GlobalTransform` của chính camera để chiếu một điểm 3D của thế giới lên hình chữ nhật đó. Trục Y của kết quả tăng xuống dưới, nên `viewport.max.y` là mép dưới.

Khi game tạo `Camera3d`, Bevy gắn `Camera` lên cùng đối tượng. `Camera3d` cung cấp cấu hình cho góc nhìn 3D, còn `GlobalTransform` cung cấp vị trí và hướng nhìn trong thế giới. Game dùng [[Knowledge/Bevy/world_to_ndc|world_to_ndc]] để kiểm tra điểm đáp của bước lùi và vị trí người chơi so với biên nhìn. Ví dụ dưới đây minh họa cách kiểm tra tương ứng theo pixel logic bằng `screen_position.y >= viewport.max.y`.

## Ví dụ — Cùng một điểm đáp, hai vị trí camera

Cần Rust hỗ trợ edition 2024, Cargo và Bevy 0.20.1. Từ root repo, tạo thư mục `tmp/camera-note/src` và lưu nội dung sau vào `tmp/camera-note/Cargo.toml`.

```toml
[package]
name = "camera-note"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", default-features = false, features = ["bevy_camera"] }
```

Chép chương trình vào `tmp/camera-note/src/main.rs`. Ví dụ dùng phép chiếu trực giao như game, với khung nhìn giả lập 800 × 600 và camera nhìn thẳng theo Z âm. Chương trình tự cấu hình vùng hiển thị và phép chiếu để chạy được trong terminal. Trong game Bevy thực hiện phần cập nhật đó.

```rust
use bevy::{
    camera::{CameraProjection, RenderTargetInfo},
    prelude::*,
};

fn main() {
    let projection = OrthographicProjection {
        area: Rect::from_corners(Vec2::new(-4.0, -3.0), Vec2::new(4.0, 3.0)),
        ..OrthographicProjection::default_3d()
    };
    let mut camera = Camera::default();

    camera.computed.clip_from_view = projection.get_clip_from_view();
    camera.computed.target_info = Some(RenderTargetInfo {
        physical_size: UVec2::new(800, 600),
        scale_factor: 1.0,
    });

    let destination = Vec3::new(2.0, 0.0, -5.0);
    let viewport = camera.logical_viewport_rect().unwrap();

    for camera_y in [1.0, 4.0] {
        let camera_transform = GlobalTransform::from_xyz(2.0, camera_y, 0.0);
        let screen_position = camera.world_to_viewport(&camera_transform, destination).unwrap();
        let reaches_bottom = screen_position.y >= viewport.max.y;

        println!("y={:.0}, cham hoac qua mep duoi={reaches_bottom}", screen_position.y);
    }
}
```

Từ root repo, chạy `cp Cargo.lock tmp/camera-note/Cargo.lock` để dùng lại các phiên bản dependency đã được khóa trong game. Sau đó chạy `cargo run --manifest-path tmp/camera-note/Cargo.toml`. Chương trình in hai dòng sau.

```text
y=400, cham hoac qua mep duoi=false
y=700, cham hoac qua mep duoi=true
```

**Thử lỗi compiler.** Thay `GlobalTransform::from_xyz(...)` bằng `Transform::from_xyz(...)`. `world_to_viewport` yêu cầu `&GlobalTransform`, nên compiler báo kiểu truyền vào `&Transform` không khớp. Nếu truyền một `&GlobalTransform` hợp lệ nhưng thuộc camera khác, code vẫn có thể biên dịch và cho tọa độ chiếu sai.

**Kiểm tra.** Đã chạy chương trình trong thư mục tạm với Bevy 0.20.1 và xác nhận hai giá trị `400` và `700`. Bản đổi sang `Transform` báo lỗi `E0308` như dự kiến. Ví dụ kiểm tra phép chiếu trong terminal.

## Liên hệ

- [[Knowledge/Bevy/Camera3d|Camera3d]] cung cấp cấu hình camera 3D cho đối tượng có `Camera`.
- [[Knowledge/Bevy/OrthographicProjection|OrthographicProjection]] là kiểu phép chiếu được dùng trong game và ví dụ.
- [[Knowledge/Bevy/GlobalTransform|GlobalTransform]] giải thích dữ liệu vị trí và hướng của camera trong thế giới.
- [[Codebase/Review theo task/06 - Chặn ô có cây đá và giới hạn phía sau#start_hop: quyết định có được nhảy hay không|Kiểm tra bước lùi trong start_hop]] dùng kết quả chiếu để giới hạn điểm đáp.
