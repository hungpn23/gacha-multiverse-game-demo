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
Mỗi ví dụ là chương trình độc lập: thay toàn bộ `tmp/bevy-learning/src/main.rs` bằng code của ví dụ rồi chạy lệnh ngay dưới ví dụ. Các ví dụ chỉ in kết quả, không mở cửa sổ; chúng cần biên dịch và liên kết Bevy. Có thể cần mạng để Cargo tải dependency nếu máy chưa có sẵn.

## Ví dụ 1 — Đặt màu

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

## Ví dụ 2 — Đặt độ nhám

```rust
use bevy::prelude::*;

fn main() {
    let material = StandardMaterial { perceptual_roughness: 0.2, ..default() };
    println!("{}", material.perceptual_roughness);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `0.2`; giá trị này là dữ liệu, ví dụ không vẽ bề mặt.
**Thử lỗi compiler:** Đổi `perceptual_roughness` thành tên field không tồn tại; compiler báo field không hợp lệ.

## Ví dụ 3 — Đưa vật liệu vào kho

```rust
use bevy::prelude::*;

fn main() {
    let mut materials = Assets::<StandardMaterial>::default();
    let handle = materials.add(Color::srgb(0.9, 0.5, 0.3));
    let material = MeshMaterial3d(handle);
    let found = materials.get(&material.0);
    println!("{}", found.is_some());
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `true`: tìm được vật liệu qua định danh.
**Thử lỗi compiler:** Đổi kho thành `Assets::<Mesh>`; compiler không thể thêm màu vào kho mesh.

## Kiểm tra

Đã biên dịch và chạy từng ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm có bật `dynamic_linking`; kết quả in ra đúng như ghi trên máy hiện tại. Lệnh hướng dẫn dùng `src/main.rs` chưa được chạy nguyên văn. Ví dụ không kiểm tra hiển thị đồ họa.

## Liên hệ

- [[Maps/Bevy foundations|Các khái niệm nền]]: phần tổng hợp giải thích những thành phần cơ bản của ứng dụng; không khẳng định ông đã nắm các nội dung đó.
- [[Knowledge/Bevy/Assets|Assets]]: Vật liệu có thể được lưu trong kho và tham chiếu từ đối tượng.

## Tự kiểm tra

1. StandardMaterial biểu diễn điều gì và dùng khi nào?
2. Tự thay một giá trị trong ví dụ 2, dự đoán rồi chạy để kiểm tra kết quả.
3. Phân biệt lỗi kiểu dữ liệu với trường hợp chương trình chạy nhưng cảnh không hiển thị như mong đợi.
