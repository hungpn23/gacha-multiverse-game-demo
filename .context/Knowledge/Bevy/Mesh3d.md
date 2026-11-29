---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Mesh3d

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi nào dùng

`Mesh3d` là component giữ handle tới một `Mesh`. Gắn nó vào entity để khai báo hình học 3D của entity, còn dữ liệu hình học nằm trong `Assets<Mesh>`. Khi dùng renderer thông thường, entity vẫn cần cấu hình vật liệu, góc nhìn và những điều kiện hiển thị phù hợp; có `Mesh3d` một mình không đảm bảo nhìn thấy vật thể.

## Chuẩn bị chung

Cần Rust, Cargo và Bevy 0.20.1; các ví dụ độc lập, chạy bằng Cargo, không mở cửa sổ. Từ root dự án, tạo thư mục `tmp/bevy-learning/src`, và tạo `tmp/bevy-learning/Cargo.toml` như sau:

```toml
[package]
name = "bevy-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = "=0.20.1"
```

Trước mỗi ví dụ, copy toàn bộ code của ví dụ vào `tmp/bevy-learning/src/main.rs`. Có thể cần mạng nếu các dependency chưa có trên máy.

## Ví dụ 1 — Gắn handle hình học

Mục đích và kết quả dự kiến: Lấy lại mesh qua handle trong component; in `true`.

```rust
use bevy::prelude::*;

fn main() {
    let mut meshes = Assets::<Mesh>::default();
    let handle = meshes.add(Cuboid::default());
    let component = Mesh3d(handle);
    let found = meshes.get(&component.0);
    println!("{}", found.is_some());
}
```

Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.

**Thử gây lỗi compiler:** Thay kho bằng `Assets::<StandardMaterial>`; compiler không chấp nhận `Cuboid` như vật liệu hoặc handle đó cho `Mesh3d`.

## Ví dụ 2 — Gắn vào entity

Mục đích và kết quả dự kiến: Tạo entity có component hình học; in `true`. Chương trình này không vẽ hình.

```rust
use bevy::prelude::*;

fn main() {
    let mut meshes = Assets::<Mesh>::default();
    let handle = meshes.add(Cuboid::default());
    let mut world = World::new();
    let entity = world.spawn(Mesh3d(handle));
    let id = entity.id();
    let component = world.get::<Mesh3d>(id);
    println!("{}", component.is_some());
}
```

Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.

**Thử gây lỗi compiler:** Đổi `Mesh3d(handle)` thành `Mesh3d(42)`; compiler báo đối số không phải handle của mesh.

## Ví dụ 3 — Dùng chung một hình

Mục đích và kết quả dự kiến: Hai component tham chiếu cùng một mesh; in `true`.

```rust
use bevy::prelude::*;

fn main() {
    let mut meshes = Assets::<Mesh>::default();
    let handle = meshes.add(Cuboid::default());
    let first = Mesh3d(handle.clone());
    let second = Mesh3d(handle);
    println!("{}", first.0 == second.0);
}
```

Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.

**Thử gây lỗi compiler:** Bỏ `.clone()` khỏi `first` rồi vẫn dùng `handle` ở dòng sau. Compiler báo giá trị đã được chuyển.

## Kiểm tra

Đã biên dịch và chạy từng ví dụ với Bevy 0.20.1 trong dự án tạm, dùng cấu hình `dynamic_linking` như dự án. Đã kiểm tra kết quả in ra; các ví dụ không kiểm tra đồ họa. Lệnh dùng `src/main.rs` ở trên chưa chạy nguyên văn.

## Liên hệ

- [[Knowledge/Bevy/Mesh|Mesh]] chứa dữ liệu hình học mà handle của `Mesh3d` trỏ tới.
- [[Knowledge/Bevy/Assets|Assets]] là kho chứa mesh; ví dụ tra lại dữ liệu thông qua handle.
- [[Knowledge/Bevy/MeshMaterial3d|MeshMaterial3d]] gắn vật liệu cho entity để hiển thị với vật liệu phù hợp.

## Tự kiểm tra

1. `Mesh3d` chứa dữ liệu hình học hay handle tới dữ liệu đó?
2. Ở ví dụ 3, sửa dữ liệu được chia sẻ sẽ có ý nghĩa gì với hai entity?
3. Vì sao có component này mà chưa chắc nhìn thấy hình?
