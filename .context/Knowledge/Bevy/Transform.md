---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
# Transform

**Mức độ:** Chưa đánh giá.

## Định nghĩa và tác dụng

Transform mô tả vị trí, hướng xoay và tỉ lệ của đối tượng so với hệ tọa độ cha. Dùng khi cần đặt hoặc thay đổi vị trí, hướng hay kích thước đối tượng trong cảnh.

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

## Ví dụ — Đặt vị trí

```rust
use bevy::prelude::*;

fn main() {
    let transform = Transform::from_xyz(3.0, 2.0, 1.0);
    println!("{}", transform.translation.y);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `2`: tọa độ đứng được đặt thành 2.
**Thử lỗi compiler:** Thay đối số `2.0` bằng chuỗi; compiler báo sai kiểu.

## Kiểm tra

Đã biên dịch và chạy ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm có bật `dynamic_linking`; kết quả in ra đúng như ghi trên máy hiện tại. Lệnh hướng dẫn dùng `src/main.rs` chưa được chạy nguyên văn. Ví dụ không kiểm tra hiển thị đồ họa.

## Liên hệ

- [[Maps/Bevy foundations|Các khái niệm nền]]: phần tổng hợp giải thích những thành phần cơ bản của ứng dụng; không khẳng định ông đã nắm các nội dung đó.
- [[Knowledge/Bevy/Camera3d|Camera3d]]: Góc nhìn có thể dùng vị trí và hướng do Transform cung cấp.
