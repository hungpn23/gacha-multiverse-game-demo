---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
# Color

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`Color` biểu diễn màu trong Bevy. `Color::srgb(r, g, b)` tạo màu theo ba thành phần đỏ, xanh lá và xanh dương trong không gian sRGB. Có thể dùng nó đặt màu cho các vật thể thông qua vật liệu. Các con số trong ví dụ nằm trong khoảng 0–1; ánh sáng và cách dựng hình cũng ảnh hưởng màu trông thấy. Ví dụ chỉ so sánh dữ liệu màu, không kiểm tra màu trên màn hình.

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

## Ví dụ — Màu sàn

Mục đích: tạo màu cho sàn và kiểm tra dữ liệu màu. Kết quả dự kiến: `true`.

```rust
use bevy::prelude::Color;
fn main() {
    let floor_color = Color::srgb(0.3, 0.5, 0.3);
    let expected = Color::srgb(0.3, 0.5, 0.3);
    println!("{}", floor_color == expected);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. **Thử lỗi compiler:** thay `0.3` đầu tiên bằng chuỗi `"0.3"`; đối số cần là số.

## Kiểm tra và giới hạn

ví dụ được chạy riêng bằng Cargo với Bevy 0.20.1 trong thư mục tạm; stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không mở cửa sổ; dữ liệu màu giống nhau không đảm bảo ảnh hiển thị giống nhau khi ánh sáng khác.

## Liên hệ

- [[Knowledge/Bevy/StandardMaterial|StandardMaterial]]: nhận màu để mô tả bề mặt vật trong cảnh.
- [[Knowledge/Bevy/PointLight|PointLight]]: ánh sáng ảnh hưởng màu vật được nhìn thấy.
