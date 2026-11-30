---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Default

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`Default` là trait cho phép một kiểu cung cấp giá trị mặc định qua `default()`. Giá trị cụ thể phụ thuộc kiểu; không được tự giả định mọi trường đều là 0 hay giống nhau giữa các phiên bản. Có thể dùng giá trị mặc định của cửa sổ, thiết lập chuột, camera và ánh sáng; sau đó một số trường được thay đổi theo ý đồ chơi.

## Chuẩn bị chung

Cần Rust, Cargo và Bevy **0.20.1**. Từ root dự án, tạo thư mục và file:

```sh
mkdir -p tmp/game-knowledge/src
cat > tmp/game-knowledge/Cargo.toml <<'TOML'
[package]
name = "game-knowledge"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
TOML
```

Ví dụ độc lập: thay toàn bộ `tmp/game-knowledge/src/main.rs` bằng code của ví dụ và chạy lệnh bên dưới. Cargo cần dependency đã tải hoặc kết nối mạng.

## Ví dụ — Vị trí mặc định

Mục đích: tạo vị trí ban đầu rồi đọc tọa độ đứng. Kết quả dự kiến: `0`.

```rust
use bevy::prelude::Transform;
fn main() {
    let transform = Transform::default();
    println!("{}", transform.translation.y);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. **Thử lỗi compiler:** thay `default()` bằng `missing()`; phương thức đó không tồn tại.

## Kiểm tra và giới hạn

ví dụ được chạy riêng bằng Cargo với Bevy 0.20.1 trong thư mục tạm; stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không mở cửa sổ. Một giá trị mặc định không phù hợp có thể gây hành vi không mong muốn lúc chạy dù compiler không báo lỗi.

## Liên hệ

- [[Knowledge/Rust/Trait|Trait]]: Default là một trait quy định cách cung cấp giá trị mặc định.
- [[Knowledge/Bevy/CursorOptions|CursorOptions]]: cấu hình chuột mà game tạo rồi điều chỉnh.
- [[Knowledge/Bevy/Transform|Transform]]: ví dụ về kiểu có giá trị mặc định.
