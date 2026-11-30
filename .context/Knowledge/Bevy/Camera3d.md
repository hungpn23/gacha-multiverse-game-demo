---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
	# Camera3d

**Mức độ:** Chưa đánh giá.

## Định nghĩa và tác dụng

Camera3d đánh dấu một góc nhìn để tạo hình ảnh ba chiều. Dùng nó cùng vị trí, hướng và hệ thống hiển thị của ứng dụng khi cần nhìn thấy cảnh. Tạo dữ liệu góc nhìn đơn lẻ chưa tự vẽ ra cửa sổ.

## Chuẩn bị chung

Cần Rust và Cargo, cùng Bevy **0.20.1**. Từ root dự án, tạo thư mục `tmp/bevy-learning/src` và file `tmp/bevy-learning/Cargo.toml` với nội dung:
```toml
[package]
name = "bevy-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = "=0.20.1"
```
Ví dụ là chương trình độc lập: thay toàn bộ `tmp/bevy-learning/src/main.rs` bằng code của ví dụ rồi chạy lệnh ngay dưới ví dụ. Ví dụ chỉ in kết quả, không mở cửa sổ; ví dụ cần biên dịch và liên kết Bevy. Có thể cần mạng để Cargo tải dependency nếu máy chưa có sẵn.

## Ví dụ — Tạo góc nhìn

```rust
use bevy::prelude::*;

fn main() {
    let mut world = World::new();
    let camera = world.spawn(Camera3d::default());
    let entity = camera.id();
    let found = world.get::<Camera3d>(entity);
    println!("{}", found.is_some());
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `true`: đối tượng đã có dữ liệu góc nhìn.
**Thử lỗi compiler:** Thay `Camera3d::default()` bằng `Camera3d::missing()`; compiler báo method không tồn tại.

## Kiểm tra

Đã biên dịch và chạy ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm có bật `dynamic_linking`; kết quả in ra đúng như ghi trên máy hiện tại. Lệnh hướng dẫn dùng `src/main.rs` chưa được chạy nguyên văn. Ví dụ không kiểm tra hiển thị đồ họa.

## Liên hệ

- [[Maps/Bevy foundations|Các khái niệm nền]]: phần tổng hợp giải thích những thành phần cơ bản của ứng dụng; không khẳng định ông đã nắm các nội dung đó.
- [[Knowledge/Bevy/Transform|Transform]]: Transform đặt vị trí và hướng của góc nhìn.
