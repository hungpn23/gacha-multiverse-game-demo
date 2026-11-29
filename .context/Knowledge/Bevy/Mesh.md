---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
# Mesh

**Mức độ:** Chưa đánh giá.

## Định nghĩa và tác dụng

Mesh là dữ liệu hình học của một hình: các đỉnh và cách chúng tạo thành bề mặt. Trong cảnh 3D, dùng mesh khi cần mô tả hình để vẽ; bản thân mesh không quyết định màu hay vị trí.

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

## Ví dụ 1 — Tạo hình hộp

```rust
use bevy::prelude::*;

fn main() {
    let mesh = Mesh::from(Cuboid::new(1.0, 1.0, 1.0));
    println!("{}", mesh.count_vertices() > 0);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `true`: hình có các đỉnh.
**Thử lỗi compiler:** Đổi `Cuboid::new(1.0, 1.0, 1.0)` thành `"box"`; compiler không thể chuyển chuỗi thành mesh theo cách này.

## Ví dụ 2 — So sánh hai hình

```rust
use bevy::prelude::*;

fn main() {
    let small = Mesh::from(Cuboid::new(1.0, 1.0, 1.0));
    let large = Mesh::from(Cuboid::new(4.0, 1.0, 1.0));
    println!("{}", small.count_vertices() == large.count_vertices());
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `true`: hai hình hộp cùng cấu trúc dù kích thước khác.
**Thử lỗi compiler:** Đổi `small.count_vertices()` thành `small.count_vertices`; compiler báo đang lấy method như field.

## Ví dụ 3 — Đưa hình vào kho dữ liệu

```rust
use bevy::prelude::*;

fn main() {
    let mut meshes = Assets::<Mesh>::default();
    let handle = meshes.add(Mesh::from(Cuboid::default()));
    let mesh = Mesh3d(handle);
    let found = meshes.get(&mesh.0);
    println!("{}", found.is_some());
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `true`: dữ liệu hình được tìm thấy qua định danh.
**Thử lỗi compiler:** Đổi `Assets::<Mesh>` thành `Assets::<StandardMaterial>`; compiler từ chối thêm mesh vào kho vật liệu.

## Kiểm tra

Đã biên dịch và chạy từng ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm có bật `dynamic_linking`; kết quả in ra đúng như ghi trên máy hiện tại. Lệnh hướng dẫn dùng `src/main.rs` chưa được chạy nguyên văn. Ví dụ không kiểm tra hiển thị đồ họa.

## Liên hệ

- [[Maps/Bevy foundations|Các khái niệm nền]]: phần tổng hợp giải thích những thành phần cơ bản của ứng dụng; không khẳng định ông đã nắm các nội dung đó.
- [[Knowledge/Bevy/Cuboid|Cuboid]]: Hình hộp có thể được chuyển thành dữ liệu hình học; mesh còn có thể mô tả những hình khác.

## Tự kiểm tra

1. Mesh biểu diễn điều gì và dùng khi nào?
2. Tự thay một giá trị trong ví dụ 2, dự đoán rồi chạy để kiểm tra kết quả.
3. Phân biệt lỗi kiểu dữ liệu với trường hợp chương trình chạy nhưng cảnh không hiển thị như mong đợi.
