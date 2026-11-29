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

`Color` biểu diễn màu trong Bevy. `Color::srgb(r, g, b)` tạo màu theo ba thành phần đỏ, xanh lá và xanh dương trong không gian sRGB. Trong `src/scene.rs`, game dùng nó đặt màu sàn, hai khối và tường thông qua vật liệu. Các con số trong code đang nằm trong khoảng 0–1; ánh sáng và cách dựng hình cũng ảnh hưởng màu trông thấy. Ví dụ chỉ so sánh dữ liệu màu, không kiểm tra màu trên màn hình.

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

Mỗi ví dụ độc lập: thay toàn bộ `tmp/game-knowledge/src/main.rs` bằng code của ví dụ và chạy lệnh bên dưới. Cargo cần dependency đã tải hoặc kết nối mạng.

## Ví dụ 1 — Màu sàn

Mục đích: tạo đúng màu đang dùng cho sàn và kiểm tra dữ liệu màu. Kết quả dự kiến: `true`.

```rust
use bevy::prelude::Color;
fn main() {
    let floor_color = Color::srgb(0.3, 0.5, 0.3);
    let expected = Color::srgb(0.3, 0.5, 0.3);
    println!("{}", floor_color == expected);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. **Thử lỗi compiler:** thay `0.3` đầu tiên bằng chuỗi `"0.3"`; đối số cần là số.

## Ví dụ 2 — Phân biệt hai khối

Mục đích: hai khối hiện dùng dữ liệu màu khác nhau. Kết quả dự kiến: `true`.

```rust
use bevy::prelude::Color;
fn main() {
    let blue_box = Color::srgb(0.3, 0.5, 0.9);
    let orange_box = Color::srgb(0.9, 0.5, 0.3);
    println!("{}", blue_box != orange_box);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. **Thử lỗi compiler:** xóa một đối số của `srgb`; hàm cần ba thành phần.

## Ví dụ 3 — Gắn màu vào vật liệu tường

Mục đích: tạo vật liệu với màu xám như tường trong cảnh. Kết quả dự kiến: `true`.

```rust
use bevy::prelude::{Color, StandardMaterial};
fn main() {
    let wall_color = Color::srgb(0.5, 0.5, 0.5);
    let wall_material = StandardMaterial::from(wall_color);
    println!("{}", wall_material.base_color == wall_color);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. **Thử lỗi compiler:** thay `wall_color` trong `StandardMaterial::from` bằng chuỗi; vật liệu không thể tạo từ kiểu đó theo cách này.

## Kiểm tra và giới hạn

Ba ví dụ được chạy riêng bằng Cargo với Bevy 0.20.1 trong thư mục tạm; stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không mở cửa sổ; dữ liệu màu giống nhau không đảm bảo ảnh hiển thị giống nhau khi ánh sáng khác.

## Liên hệ

- [[Knowledge/Bevy/StandardMaterial|StandardMaterial]]: nhận màu để mô tả bề mặt vật trong cảnh.
- [[Knowledge/Bevy/PointLight|PointLight]]: ánh sáng ảnh hưởng màu vật được nhìn thấy.

## Tự kiểm tra

1. Vì sao ba số màu không phải tọa độ của vật?
2. Đổi một thành phần màu sàn và dự đoán so sánh ở ví dụ 1.
3. Vì sao kết quả so sánh màu không kiểm chứng được màu trên màn hình?
