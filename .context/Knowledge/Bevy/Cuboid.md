---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
# Cuboid

**Mức độ:** Chưa đánh giá.

## Định nghĩa và tác dụng

Cuboid là hình hộp chữ nhật ba chiều, xác định bằng kích thước theo ba trục. Dùng nó để tạo hình đơn giản như sàn hoặc khối hộp trước khi cần mô hình chi tiết.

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

## Ví dụ 1 — Khối lập phương

```rust
use bevy::prelude::*;

fn main() {
    let shape = Cuboid::new(1.0, 1.0, 1.0);
    println!("{}", shape.half_size.x);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `0.5`: thuộc tính ghi nửa kích thước.
**Thử lỗi compiler:** Bỏ một đối số trong `Cuboid::new`; compiler báo sai số lượng đối số.

## Ví dụ 2 — Sàn mỏng

```rust
use bevy::prelude::*;

fn main() {
    let floor = Cuboid::new(10.0, 0.2, 10.0);
    println!("{}", floor.half_size.y < floor.half_size.x);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `true`: sàn mỏng theo chiều đứng.
**Thử lỗi compiler:** Thay `0.2` bằng `"0.2"`; compiler báo sai kiểu số.

## Ví dụ 3 — Tạo dữ liệu hình học

```rust
use bevy::prelude::*;

fn main() {
    let shape = Cuboid::new(1.0, 2.0, 1.0);
    let mesh = Mesh::from(shape);
    println!("{}", mesh.count_vertices() > 0);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `true`: hình hộp đã được chuyển thành dữ liệu hình học.
**Thử lỗi compiler:** Đổi `Mesh::from(shape)` thành `Mesh::from("shape")`; compiler không hỗ trợ chuyển chuỗi như vậy.

## Kiểm tra

Đã biên dịch và chạy từng ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm có bật `dynamic_linking`; kết quả in ra đúng như ghi trên máy hiện tại. Lệnh hướng dẫn dùng `src/main.rs` chưa được chạy nguyên văn. Ví dụ không kiểm tra hiển thị đồ họa.

## Liên hệ

- [[Maps/Bevy foundations|Các khái niệm nền]]: phần tổng hợp giải thích những thành phần cơ bản của ứng dụng; không khẳng định ông đã nắm các nội dung đó.
- [[Knowledge/Bevy/Mesh|Mesh]]: Hình hộp có thể được chuyển thành dữ liệu hình học để hiển thị.

## Tự kiểm tra

1. Cuboid biểu diễn điều gì và dùng khi nào?
2. Tự thay một giá trị trong ví dụ 2, dự đoán rồi chạy để kiểm tra kết quả.
3. Phân biệt lỗi kiểu dữ liệu với trường hợp chương trình chạy nhưng cảnh không hiển thị như mong đợi.
