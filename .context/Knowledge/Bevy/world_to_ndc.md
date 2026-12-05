---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
# world_to_ndc

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi dùng

`Camera::world_to_ndc()` lấy một điểm trong thế giới và vị trí, hướng của camera để tính tọa độ chuẩn hóa của điểm sau phép chiếu. Với `Vec3` đầu vào, kết quả thành công là `Some(Vec3)`. Trong vùng nhìn, X chạy từ `-1` ở mép trái đến `1` ở mép phải, Y chạy từ `-1` ở mép dưới đến `1` ở mép trên, và Z biểu diễn độ sâu từ `0` ở giới hạn xa đến `1` ở giới hạn gần.

Dùng hàm này để so điểm với biên camera mà không cần đơn vị pixel. `world_to_ndc()` có thể trả về X hoặc Y ngoài khoảng `[-1, 1]`. Game giữ các giá trị đó để xác định điểm vượt biên, sau khi kiểm tra camera đã có đích hiển thị và độ sâu nằm trong `[0, 1]`. `world_to_viewport()` tiếp tục đổi kết quả sang tọa độ 2D theo pixel logic, với Y tăng xuống dưới.

## Ví dụ — Cùng một điểm, ba độ cao camera

Cần Cargo, Rust hỗ trợ edition 2024 và Bevy 0.20.1. Từ root repo, tạo `tmp/camera-ndc-note/src` và lưu nội dung sau vào `tmp/camera-ndc-note/Cargo.toml`.

```toml
[package]
name = "camera-ndc-note"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", default-features = false, features = ["bevy_camera"] }
```

Chép ví dụ vào `tmp/camera-ndc-note/src/main.rs`. Ví dụ thiết lập phép chiếu trực giao và di chuyển camera theo độ cao để điểm đáp lần lượt ở trong khung, chạm và vượt mép dưới. Ví dụ gọi trực tiếp hàm của Bevy, còn game đi qua `project_to_ndc` để kiểm tra cả đích hiển thị và độ sâu.

```rust
use bevy::{camera::CameraProjection, prelude::*};

fn main() {
    let projection = OrthographicProjection {
        area: Rect::from_corners(Vec2::splat(-4.0), Vec2::splat(4.0)),
        ..OrthographicProjection::default_3d()
    };
    let mut camera = Camera::default();
    let destination = Vec3::new(2.0, 0.0, -5.0);

    camera.computed.clip_from_view = projection.get_clip_from_view();

    for camera_y in [2.0, 4.0, 5.0] {
        let camera_transform = GlobalTransform::from_xyz(2.0, camera_y, 0.0);
        let ndc = camera.world_to_ndc(&camera_transform, destination).unwrap();
        let reaches_bottom = ndc.y <= -1.0;

        println!("y={:.2}, chạm hoặc vượt mép dưới={reaches_bottom}", ndc.y);
    }
}
```

Từ root, chạy `cp Cargo.lock tmp/camera-ndc-note/Cargo.lock`, rồi chạy `cargo run --manifest-path tmp/camera-ndc-note/Cargo.toml`. Kết quả dự kiến gồm ba dòng.

```text
y=-0.50, chạm hoặc vượt mép dưới=false
y=-1.00, chạm hoặc vượt mép dưới=true
y=-1.25, chạm hoặc vượt mép dưới=true
```

**Thử lỗi compiler.** Thay `GlobalTransform::from_xyz(...)` bằng `Transform::from_xyz(...)`. Đối số phải là `&GlobalTransform`, nên compiler báo kiểu không khớp. Truyền đúng kiểu nhưng lấy dữ liệu từ camera khác vẫn biên dịch và có thể cho kết quả chiếu sai.

**Kiểm tra.** Ví dụ chạy bằng Bevy 0.20.1 cho ba giá trị Y như dự kiến. Bản dùng `Transform` báo `E0308`.

## Liên hệ

- [[Knowledge/Bevy/Camera|Camera]] mô tả cấu hình phép chiếu và có ví dụ đối chiếu dùng `world_to_viewport()`.
- [[Knowledge/Bevy/GlobalTransform|GlobalTransform]] cung cấp vị trí và hướng của camera trong thế giới.
- [[Knowledge/Bevy/OrthographicProjection|OrthographicProjection]] thiết lập phép chiếu trực giao dùng trong game và trong ví dụ.
