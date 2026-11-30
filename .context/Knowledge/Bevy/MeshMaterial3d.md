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

## Ví dụ — Gắn vật liệu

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

## Kiểm tra

Đã biên dịch và chạy ví dụ với Bevy 0.20.1 trong dự án tạm, dùng cấu hình `dynamic_linking`. Đã kiểm tra kết quả in ra; ví dụ không kiểm tra đồ họa. Lệnh dùng `src/main.rs` ở trên chưa chạy nguyên văn.

## Liên hệ

- [[Knowledge/Bevy/StandardMaterial|StandardMaterial]] mô tả các thuộc tính bề mặt, còn `MeshMaterial3d` giữ handle tới vật liệu.
- [[Knowledge/Bevy/Assets|Assets]] lưu vật liệu để component tham chiếu.
- [[Knowledge/Bevy/Mesh3d|Mesh3d]] khai báo hình học; vật liệu và hình học là hai component riêng.
