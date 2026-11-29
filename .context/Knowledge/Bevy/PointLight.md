---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
# PointLight

**Mức độ:** Chưa đánh giá.

## Định nghĩa và tác dụng

PointLight là nguồn sáng phát ra từ một vị trí theo mọi hướng. Dùng khi muốn mô phỏng nguồn sáng cục bộ, như bóng đèn; vị trí của nó được xác định trong cảnh.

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

## Ví dụ 1 — Cường độ mặc định

```rust
use bevy::prelude::*;

fn main() {
    let light = PointLight::default();
    println!("{}", light.intensity > 0.0);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `true`: nguồn sáng mặc định có cường độ dương.
**Thử lỗi compiler:** Thay `PointLight::default()` bằng `PointLight::missing()`; compiler báo method không tồn tại.

## Ví dụ 2 — Đặt cường độ

```rust
use bevy::prelude::*;

fn main() {
    let mut light = PointLight::default();
    light.intensity = 1000.0;
    println!("{}", light.intensity);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `1000`: dữ liệu cường độ được đổi.
**Thử lỗi compiler:** Bỏ `mut` khỏi biến `light`; compiler từ chối phép gán.

## Ví dụ 3 — Đặt phạm vi

```rust
use bevy::prelude::*;

fn main() {
    let light = PointLight { range: 12.0, ..default() };
    println!("{}", light.range);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `12`: phạm vi được thiết lập; ví dụ không dựng cửa sổ.
**Thử lỗi compiler:** Thay `12.0` bằng `"12"`; compiler báo sai kiểu field.

## Kiểm tra

Đã biên dịch và chạy từng ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm có bật `dynamic_linking`; kết quả in ra đúng như ghi trên máy hiện tại. Lệnh hướng dẫn dùng `src/main.rs` chưa được chạy nguyên văn. Ví dụ không kiểm tra hiển thị đồ họa.

## Liên hệ

- [[Maps/Bevy foundations|Các khái niệm nền]]: phần tổng hợp giải thích những thành phần cơ bản của ứng dụng; không khẳng định ông đã nắm các nội dung đó.
- [[Knowledge/Bevy/Transform|Transform]]: Transform đặt vị trí nguồn sáng trong cảnh.

## Tự kiểm tra

1. PointLight biểu diễn điều gì và dùng khi nào?
2. Tự thay một giá trị trong ví dụ 2, dự đoán rồi chạy để kiểm tra kết quả.
3. Phân biệt lỗi kiểu dữ liệu với trường hợp chương trình chạy nhưng cảnh không hiển thị như mong đợi.
