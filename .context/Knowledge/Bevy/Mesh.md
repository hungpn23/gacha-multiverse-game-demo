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
Ví dụ là chương trình độc lập: thay toàn bộ `tmp/bevy-learning/src/main.rs` bằng code của ví dụ rồi chạy lệnh ngay dưới ví dụ. Ví dụ chỉ in kết quả, không mở cửa sổ; ví dụ cần biên dịch và liên kết Bevy. Có thể cần mạng để Cargo tải dependency nếu máy chưa có sẵn.

## Ví dụ — Tạo hình hộp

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

## Kiểm tra

Đã biên dịch và chạy ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm có bật `dynamic_linking`; kết quả in ra đúng như ghi trên máy hiện tại. Lệnh hướng dẫn dùng `src/main.rs` chưa được chạy nguyên văn. Ví dụ không kiểm tra hiển thị đồ họa.

## Liên hệ

- [[Maps/Bevy foundations|Các khái niệm nền]]: phần tổng hợp giải thích những thành phần cơ bản của ứng dụng; không khẳng định ông đã nắm các nội dung đó.
- [[Knowledge/Bevy/Cuboid|Cuboid]]: Hình hộp có thể được chuyển thành dữ liệu hình học; mesh còn có thể mô tả những hình khác.
