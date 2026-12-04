---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Bundle

**Mức độ** — Chưa đánh giá.

## Định nghĩa và tác dụng

`Bundle` là trait Bevy dùng để biết một giá trị cung cấp những component nào cho cùng một entity. Trong `spawn<T: Bundle>(&mut self, bundle: T)`, `bundle` là tên tham số, `T` là kiểu của giá trị được truyền, và `T: Bundle` yêu cầu kiểu đó có thể cung cấp component theo cách Bevy hiểu.

Một component đã dùng được như một bundle. Tuple gom nhiều component khác kiểu vào một đối số, chẳng hạn `(CameraMarker, CameraPosition(12))`. `#[derive(Bundle)]` cho phép viết một nhóm có tên trường, như `CameraSetup { camera: CameraMarker, position: CameraPosition(12) }`. Với cả hai cách, Bevy gắn từng component vào entity. Các system đọc từng component cần dùng.

Dùng tuple khi nhóm ngắn và các giá trị đã rõ vai trò. Dùng struct có tên trường khi muốn chỗ gọi thể hiện vai trò từng giá trị hoặc muốn dùng lại nhóm đó.

## Ví dụ độc lập

Trong `src/camera.rs`, `setup_camera` gom cấu hình để tạo một camera. Ví dụ dưới đây thay các kiểu camera thật bằng hai component nhỏ để thấy rõ hai cách gom cho cùng kết quả, đồng thời minh họa trường hợp truyền một component.

Cần Rust hỗ trợ edition 2024 và Cargo. Từ root repo, tạo `tmp/bevy-bundle/src` và đặt manifest sau ở `tmp/bevy-bundle/Cargo.toml`. Ví dụ dùng phần quản lý entity của Bevy 0.20.1 và chạy trong terminal.

```toml
[package]
name = "bevy-bundle"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy_ecs = "=0.20.1"
```

Chép đoạn dưới vào `tmp/bevy-bundle/src/main.rs`.

```rust
use bevy_ecs::prelude::*;

#[derive(Component)]
struct CameraMarker;

#[derive(Component)]
struct CameraPosition(i32);

#[derive(Bundle)]
struct CameraSetup {
    camera: CameraMarker,
    position: CameraPosition,
}

fn main() {
    let mut world = World::new();
    let (tuple_id, named_id, single_id) = {
        let mut commands = world.commands();

        let tuple_camera = commands.spawn((CameraMarker, CameraPosition(12)));
        let tuple_id = tuple_camera.id();

        let named_camera = commands.spawn(CameraSetup {
            camera: CameraMarker,
            position: CameraPosition(12),
        });
        let named_id = named_camera.id();

        let single_camera = commands.spawn(CameraMarker);
        let single_id = single_camera.id();

        (tuple_id, named_id, single_id)
    };

    world.flush();

    let tuple_position = world.get::<CameraPosition>(tuple_id).map(|position| position.0);
    let named_position = world.get::<CameraPosition>(named_id).map(|position| position.0);
    let single_position = world.get::<CameraPosition>(single_id).map(|position| position.0);

    println!("{tuple_position:?}, {named_position:?}, {single_position:?}");
}
```

Chạy `cargo run --manifest-path tmp/bevy-bundle/Cargo.toml`. Kết quả dự kiến là `Some(12), Some(12), None`. Hai entity đầu có cùng giá trị vị trí. Entity thứ ba chỉ được gắn dấu hiệu camera.

**Thử gây lỗi compiler.** Bỏ `#[derive(Bundle)]` khỏi `CameraSetup`. Compiler sẽ từ chối `commands.spawn(CameraSetup { ... })` vì kiểu đối số chưa đáp ứng `Bundle`. Đổi `CameraPosition(12)` thành `12` trong tuple cũng gây lỗi vì số nguyên chưa đáp ứng yêu cầu để làm một phần của bundle.

## Kiểm tra

Đã chạy ví dụ trích từ note trong dự án Cargo tạm với Bevy ECS 0.20.1 và nhận đúng kết quả trên. Cả hai thay đổi thử lỗi đều cho `E0277`.

## Liên hệ

- [[Knowledge/Bevy/Commands#Ví dụ — Tạo một entity|Commands]] minh họa nơi bundle được dùng để khởi tạo entity.
- [[Knowledge/Rust/Tuple|Tuple]] giải thích cách nhóm các giá trị khác kiểu vào một đối số.
- [[Knowledge/Rust/Struct|Struct]] và [[Knowledge/Rust/derive|derive]] giải thích kiểu có tên trường và cách sinh phần triển khai cho `Bundle`.
- [[Knowledge/Rust/Generic|Generic]] và [[Knowledge/Rust/Trait|Trait]] giải thích vì sao một hàm có thể nhận nhiều kiểu qua ràng buộc `T: Bundle`.

