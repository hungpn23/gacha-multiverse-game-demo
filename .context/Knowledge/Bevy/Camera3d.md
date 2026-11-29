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
Mỗi ví dụ là chương trình độc lập: thay toàn bộ `tmp/bevy-learning/src/main.rs` bằng code của ví dụ rồi chạy lệnh ngay dưới ví dụ. Các ví dụ chỉ in kết quả, không mở cửa sổ; chúng cần biên dịch và liên kết Bevy. Có thể cần mạng để Cargo tải dependency nếu máy chưa có sẵn.

## Ví dụ 1 — Tạo góc nhìn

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

## Ví dụ 2 — Hai góc nhìn

```rust
use bevy::prelude::*;

fn main() {
    let mut world = World::new();
    let camera = world.spawn(Camera3d::default());
    let first = camera.id();
    let camera = world.spawn(Camera3d::default());
    let second = camera.id();
    println!("{}", first != second);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `true`: đây là hai đối tượng riêng.
**Thử lỗi compiler:** Xóa dấu chấm phẩy sau khai báo `first`; compiler báo lỗi cú pháp.

## Ví dụ 3 — Góc nhìn có vị trí

```rust
use bevy::prelude::*;

fn main() {
    let mut world = World::new();
    let camera = world.spawn((Camera3d::default(), Transform::from_xyz(0.0, 2.0, 5.0)));
    let entity = camera.id();
    let transform = world.get::<Transform>(entity);
    let Some(transform) = transform else { return };
    println!("{}", transform.translation.y);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `2`: vị trí đứng đã gắn với góc nhìn; ví dụ không vẽ cảnh.
**Thử lỗi compiler:** Đổi `2.0` thành chuỗi; compiler báo sai kiểu đối số.

## Kiểm tra

Đã biên dịch và chạy từng ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm có bật `dynamic_linking`; kết quả in ra đúng như ghi trên máy hiện tại. Lệnh hướng dẫn dùng `src/main.rs` chưa được chạy nguyên văn. Ví dụ không kiểm tra hiển thị đồ họa.

## Liên hệ

- [[Maps/Bevy foundations|Các khái niệm nền]]: phần tổng hợp giải thích những thành phần cơ bản của ứng dụng; không khẳng định ông đã nắm các nội dung đó.
- [[Knowledge/Bevy/Transform|Transform]]: Transform đặt vị trí và hướng của góc nhìn.

## Tự kiểm tra

1. Camera3d biểu diễn điều gì và dùng khi nào?
2. Tự thay một giá trị trong ví dụ 2, dự đoán rồi chạy để kiểm tra kết quả.
3. Phân biệt lỗi kiểu dữ liệu với trường hợp chương trình chạy nhưng cảnh không hiển thị như mong đợi.
