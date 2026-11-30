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

Cần Rust, Cargo và Bevy 0.20.1; ví dụ độc lập, chạy bằng Cargo, không mở cửa sổ. Từ root dự án, tạo thư mục `tmp/bevy-learning/src`, và tạo `tmp/bevy-learning/Cargo.toml` như sau:

```toml
[package]
name = "bevy-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = "=0.20.1"
```

Trước ví dụ, copy toàn bộ code của ví dụ vào `tmp/bevy-learning/src/main.rs`. Có thể cần mạng nếu các dependency chưa có trên máy.

## Ví dụ — Gắn handle hình học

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

## Kiểm tra

Đã biên dịch và chạy ví dụ với Bevy 0.20.1 trong dự án tạm, dùng cấu hình `dynamic_linking`. Đã kiểm tra kết quả in ra; ví dụ không kiểm tra đồ họa. Lệnh dùng `src/main.rs` ở trên chưa chạy nguyên văn.

## Liên hệ

- [[Knowledge/Bevy/Mesh|Mesh]] chứa dữ liệu hình học mà handle của `Mesh3d` trỏ tới.
- [[Knowledge/Bevy/Assets|Assets]] là kho chứa mesh; ví dụ tra lại dữ liệu thông qua handle.
- [[Knowledge/Bevy/MeshMaterial3d|MeshMaterial3d]] gắn vật liệu cho entity để hiển thị với vật liệu phù hợp.
