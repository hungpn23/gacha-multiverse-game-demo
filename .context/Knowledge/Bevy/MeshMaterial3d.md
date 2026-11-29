---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# MeshMaterial3d

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi nào dùng

`MeshMaterial3d<M>` là component giữ handle tới vật liệu kiểu `M` của entity 3D. Với `M = StandardMaterial`, dùng nó để gắn vật liệu mô tả bề mặt cho hình học. Vật liệu được quản lý trong kho theo kiểu tương ứng; chỉ gắn vật liệu chưa đủ để đảm bảo entity được vẽ.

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

## Ví dụ 1 — Gắn vật liệu

Mục đích và kết quả dự kiến: Tìm lại vật liệu qua component; in `true`.

```rust
use bevy::prelude::*;

fn main() {
    let mut materials = Assets::<StandardMaterial>::default();
    let handle = materials.add(Color::srgb(0.3, 0.5, 0.9));
    let component = MeshMaterial3d(handle);
    let found = materials.get(&component.0);
    println!("{}", found.is_some());
}
```

Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.

**Thử gây lỗi compiler:** Đổi `materials` thành `Assets::<Mesh>`; compiler không thể thêm màu vào kho mesh theo cách này.

## Ví dụ 2 — Gắn vào entity

Mục đích và kết quả dự kiến: Entity có component vật liệu; in `true`. Ví dụ không vẽ hình.

```rust
use bevy::prelude::*;

fn main() {
    let mut materials = Assets::<StandardMaterial>::default();
    let handle = materials.add(Color::srgb(0.9, 0.5, 0.3));
    let mut world = World::new();
    let entity = world.spawn(MeshMaterial3d(handle));
    let id = entity.id();
    let material = world.get::<MeshMaterial3d<StandardMaterial>>(id);
    println!("{}", material.is_some());
}
```

Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.

**Thử gây lỗi compiler:** Thay `MeshMaterial3d(handle)` bằng `MeshMaterial3d(42)`; compiler báo đối số không phải handle vật liệu.

## Ví dụ 3 — Hai component dùng chung vật liệu

Mục đích và kết quả dự kiến: Hai component giữ handle tới cùng một vật liệu; in `true`.

```rust
use bevy::prelude::*;

fn main() {
    let mut materials = Assets::<StandardMaterial>::default();
    let handle = materials.add(Color::srgb(0.3, 0.5, 0.9));
    let first = MeshMaterial3d(handle.clone());
    let second = MeshMaterial3d(handle);
    println!("{}", first.0 == second.0);
}
```

Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.

**Thử gây lỗi compiler:** Bỏ `.clone()` ở `first` rồi vẫn dùng `handle` cho `second`. Compiler báo handle đã được chuyển.

## Kiểm tra

Đã biên dịch và chạy từng ví dụ với Bevy 0.20.1 trong dự án tạm, dùng cấu hình `dynamic_linking` như dự án. Đã kiểm tra kết quả in ra; các ví dụ không kiểm tra đồ họa. Lệnh dùng `src/main.rs` ở trên chưa chạy nguyên văn.

## Liên hệ

- [[Knowledge/Bevy/StandardMaterial|StandardMaterial]] mô tả các thuộc tính bề mặt, còn `MeshMaterial3d` giữ handle tới vật liệu.
- [[Knowledge/Bevy/Assets|Assets]] lưu vật liệu để component tham chiếu.
- [[Knowledge/Bevy/Mesh3d|Mesh3d]] khai báo hình học; vật liệu và hình học là hai component riêng.

## Tự kiểm tra

1. Vì sao cần kiểu vật liệu phù hợp với kho dữ liệu?
2. Hai entity có thể tham chiếu cùng vật liệu như thế nào?
3. Để nhìn thấy entity ngoài vật liệu còn cần xem xét những gì?
