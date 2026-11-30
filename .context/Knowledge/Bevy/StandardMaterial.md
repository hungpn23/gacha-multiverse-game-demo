---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
# StandardMaterial

**Mức độ:** Chưa đánh giá.

## Định nghĩa và tác dụng

StandardMaterial mô tả cách bề mặt phản ứng với ánh sáng, bao gồm màu và độ nhám. Dùng vật liệu này khi cần bề mặt thông dụng cho vật thể 3D.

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

## Ví dụ — Đặt màu

```rust
use bevy::prelude::*;

fn main() {
    let material = StandardMaterial::from(Color::srgb(0.3, 0.5, 0.9));
    println!("{}", material.base_color == Color::srgb(0.3, 0.5, 0.9));
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `true`: màu gốc khớp màu đã chọn.
**Thử lỗi compiler:** Thay một thành phần màu bằng chuỗi; compiler báo sai kiểu đối số.

## Kiểm tra

Đã biên dịch và chạy ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm có bật `dynamic_linking`; kết quả in ra đúng như ghi trên máy hiện tại. Lệnh hướng dẫn dùng `src/main.rs` chưa được chạy nguyên văn. Ví dụ không kiểm tra hiển thị đồ họa.

## Liên hệ

- [[Maps/Bevy foundations|Các khái niệm nền]]: phần tổng hợp giải thích những thành phần cơ bản của ứng dụng; không khẳng định ông đã nắm các nội dung đó.
- [[Knowledge/Bevy/Assets|Assets]]: Vật liệu có thể được lưu trong kho và tham chiếu từ đối tượng.
