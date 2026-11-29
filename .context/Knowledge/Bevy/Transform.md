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
Mỗi ví dụ là chương trình độc lập: thay toàn bộ `tmp/bevy-learning/src/main.rs` bằng code của ví dụ rồi chạy lệnh ngay dưới ví dụ. Các ví dụ chỉ in kết quả, không mở cửa sổ; chúng cần biên dịch và liên kết Bevy. Có thể cần mạng để Cargo tải dependency nếu máy chưa có sẵn.

## Ví dụ 1 — Đặt vị trí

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

## Ví dụ 2 — Thay đổi vị trí

```rust
use bevy::prelude::*;

fn main() {
    let mut transform = Transform::default();
    transform.translation.x = 4.0;
    println!("{}", transform.translation.x);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `4`: vị trí theo trục x đã thay đổi.
**Thử lỗi compiler:** Bỏ `mut` khỏi `let mut transform`; compiler từ chối sửa giá trị bất biến.

## Ví dụ 3 — Đặt tỉ lệ

```rust
use bevy::prelude::*;

fn main() {
    let transform = Transform::from_scale(Vec3::splat(2.0));
    println!("{}", transform.scale.x);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `2`: tỉ lệ theo trục x là 2.
**Thử lỗi compiler:** Thay `Vec3::splat(2.0)` bằng `2.0`; compiler báo hàm cần vector ba chiều.

## Kiểm tra

Đã biên dịch và chạy từng ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm có bật `dynamic_linking`; kết quả in ra đúng như ghi trên máy hiện tại. Lệnh hướng dẫn dùng `src/main.rs` chưa được chạy nguyên văn. Ví dụ không kiểm tra hiển thị đồ họa.

## Liên hệ

- [[Maps/Bevy foundations|Các khái niệm nền]]: phần tổng hợp giải thích những thành phần cơ bản của ứng dụng; không khẳng định ông đã nắm các nội dung đó.
- [[Knowledge/Bevy/Camera3d|Camera3d]]: Góc nhìn có thể dùng vị trí và hướng do Transform cung cấp.

## Tự kiểm tra

1. Transform biểu diễn điều gì và dùng khi nào?
2. Tự thay một giá trị trong ví dụ 2, dự đoán rồi chạy để kiểm tra kết quả.
3. Phân biệt lỗi kiểu dữ liệu với trường hợp chương trình chạy nhưng cảnh không hiển thị như mong đợi.
