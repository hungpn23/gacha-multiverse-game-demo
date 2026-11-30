---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
# Assets

**Mức độ:** Chưa đánh giá.

## Định nghĩa và tác dụng

Assets là kho dữ liệu dùng chung theo từng kiểu. Khi thêm hình học hoặc vật liệu, nó trả về một định danh để các đối tượng khác tham chiếu mà không phải sao chép toàn bộ dữ liệu. Dùng khi cần quản lý và chia sẻ dữ liệu được đăng ký trong ứng dụng. `add` thêm dữ liệu và trả handle; `get` tra cứu theo handle và có thể không tìm thấy; `remove` lấy dữ liệu ra khỏi kho.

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

## Ví dụ — Thêm và tìm

```rust
use bevy::prelude::*;

fn main() {
    let mut meshes = Assets::<Mesh>::default();
    let handle = meshes.add(Mesh::from(Cuboid::default()));
    let found = meshes.get(&handle);
    println!("{}", found.is_some());
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `true` vì dữ liệu đã được thêm.
**Thử lỗi compiler:** Đổi `Assets::<Mesh>` thành `Assets::<StandardMaterial>`; compiler báo dữ liệu thêm vào sai kiểu.

## Kiểm tra

Đã biên dịch và chạy ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm có bật `dynamic_linking`; kết quả in ra đúng như ghi trên máy hiện tại. Lệnh hướng dẫn dùng `src/main.rs` chưa được chạy nguyên văn. Ví dụ không kiểm tra hiển thị đồ họa.

## Liên hệ

- [[Maps/Bevy foundations|Các khái niệm nền]]: phần tổng hợp giải thích những thành phần cơ bản của ứng dụng; không khẳng định ông đã nắm các nội dung đó.
- [[Knowledge/Bevy/Mesh|Mesh]]: Dữ liệu hình học có thể được đưa vào kho để dùng qua định danh.
