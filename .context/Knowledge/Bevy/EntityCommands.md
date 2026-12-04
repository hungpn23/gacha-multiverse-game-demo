---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# EntityCommands

**Mức độ** — Chưa đánh giá.

## Định nghĩa và tác dụng

`EntityCommands` dùng để xếp thêm lệnh cho một entity cụ thể. `commands.spawn(bundle)` giữ trước một ID, xếp lệnh tạo entity với bundle và trả về `EntityCommands`. `commands.spawn_empty()` làm tương tự với một entity rỗng. Gọi `insert(...)` trên giá trị trả về sẽ xếp thêm lệnh gắn component cho cùng ID.

`Entity` là kiểu của ID. Dùng `id()` để lấy nó khi cần lưu hoặc truyền cho chỗ khác. Với một ID đã có, `commands.entity(id)` cho ông một `EntityCommands` nhắm vào ID đó. Các component thuộc về entity trong `World` và xuất hiện khi Bevy áp dụng lệnh.

## Ví dụ độc lập

Ví dụ mô phỏng ý tưởng tạo camera rỗng rồi gắn từng component. Sau khi giữ ID, chương trình dùng `commands.entity(id)` để gắn thêm vị trí. Game cũng dùng cách tra theo ID ở `src/scene.rs` để gắn dấu hiệu `River` cho một hàng.

Cần Rust hỗ trợ edition 2024 và Cargo. Từ root repo, tạo `tmp/bevy-entity-commands/src` và đặt manifest sau ở `tmp/bevy-entity-commands/Cargo.toml`. Ví dụ dùng Bevy ECS 0.20.1 và chạy trong terminal.

```toml
[package]
name = "bevy-entity-commands"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy_ecs = "=0.20.1"
```

Chép đoạn dưới vào `tmp/bevy-entity-commands/src/main.rs`.

```rust
use bevy_ecs::prelude::*;

#[derive(Component)]
struct CameraMarker;

#[derive(Component)]
struct CameraPosition(i32);

fn main() {
    let mut world = World::new();
    let camera_id = {
        let mut commands = world.commands();
        let mut camera = commands.spawn_empty();

        camera.insert(CameraMarker);

        let id = camera.id();
        let mut camera_by_id = commands.entity(id);

        camera_by_id.insert(CameraPosition(12));

        id
    };

    let before = world.get::<CameraMarker>(camera_id).is_some();

    world.flush();

    let after = world.get::<CameraMarker>(camera_id).is_some();
    let position = world.get::<CameraPosition>(camera_id).map(|position| position.0);

    println!("{before} -> {after}, vị trí: {position:?}");
}
```

Chạy `cargo run --manifest-path tmp/bevy-entity-commands/Cargo.toml`. Kết quả dự kiến là `false -> true, vị trí: Some(12)`. ID đã có trước `world.flush()`. Sau khi áp dụng lệnh, cả hai component xuất hiện trên cùng entity.

**Thử gây lỗi compiler.** Đổi `commands.entity(id)` thành `commands.spawn(id)`. Compiler sẽ từ chối vì `Entity` là kiểu ID và đối số của `spawn` phải đáp ứng `Bundle`.

## Kiểm tra

Đã chạy ví dụ trích từ note trong dự án Cargo tạm với Bevy ECS 0.20.1 và nhận đúng kết quả trên. Trường hợp truyền ID vào `spawn` cho lỗi `E0277`.

## Liên hệ

- [[Maps/Bevy foundations|Kiến thức nền Bevy]] giới thiệu `Entity`, `World` và component.
- [[Knowledge/Bevy/Commands|Commands]] giải thích lúc nào các lệnh thay đổi world được áp dụng.
- [[Knowledge/Bevy/Bundle|Bundle]] giải thích đối số mà `spawn` và `insert` nhận.
- [[Knowledge/Bevy/despawn|despawn]] minh họa việc dùng ID để xếp lệnh xóa một entity.

