---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Vec3

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`Vec3` biểu diễn ba số thực x, y, z. Có thể dùng nó để biểu diễn hướng nhìn, hướng đi và vị trí trong không gian 3D; bản thân ba số không tự cho biết chúng là hướng hay vị trí, phải xem ngữ cảnh. Ví dụ minh họa phép tính di chuyển, không vẽ cảnh.

## Chuẩn bị chung

Cần Rust, Cargo và Bevy **0.20.1**. Từ root dự án, tạo thư mục và file cấu hình bằng các lệnh:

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

Ví dụ bên dưới là chương trình độc lập: chép toàn bộ code vào `tmp/game-knowledge/src/main.rs`, rồi chạy lệnh ghi dưới ví dụ. Cần dependency đã tải hoặc kết nối mạng. Ví dụ mô phỏng phần logic liên quan, không mở cửa sổ đồ họa.

## Ví dụ — Hướng tiến ban đầu

Mục đích: Tạo hướng về phía trước theo Z âm.

```rust
use bevy::prelude::Vec3;
fn main() {
    let forward = Vec3::new(0.0, 0.0, -1.0);
    println!("{} {} {}", forward.x, forward.y, forward.z);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
0 0 -1
```

**Thử lỗi compiler:** Đổi số z thành chuỗi: Vec3::new cần số thực.

## Kiểm tra và giới hạn

Ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/Transform|Transform]]: chứa vị trí và cung cấp hướng nhìn có thể dùng khi di chuyển.
- [[Knowledge/Bevy/normalize_or_zero|normalize_or_zero]]: đưa hướng di chuyển về độ dài 1 hoặc giữ 0.
