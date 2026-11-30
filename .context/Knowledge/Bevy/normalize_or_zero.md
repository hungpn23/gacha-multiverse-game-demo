---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# normalize_or_zero

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`normalize_or_zero` đổi hướng khác 0 thành hướng có độ dài xấp xỉ 1; với đầu vào bằng 0, nó trả về 0. Game áp dụng sau khi bỏ Y khỏi hướng nhìn và sau khi cộng hướng phím, giúp không bay và không đi chéo nhanh hơn. Với giá trị quá nhỏ hoặc không hữu hạn, hàm cũng có thể trả 0; không dùng nó để khôi phục hướng đã mất. Ví dụ là tính toán, không điều khiển game thật.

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

## Ví dụ — Đi chéo

Mục đích: Hướng tiến cộng phải được đưa về độ dài 1.

```rust
use bevy::prelude::Vec3;
fn main() {
    let direction = Vec3::new(1.0, 0.0, -1.0);
    let normalized = direction.normalize_or_zero();
    println!("{:.2}", normalized.length());
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
1.00
```

**Thử lỗi compiler:** Thay direction bằng chuỗi: chuỗi không có normalize_or_zero.

## Kiểm tra và giới hạn

Ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/Vec3|Vec3]]: là kiểu hướng di chuyển được chuẩn hóa trong game.
- [[Knowledge/Bevy/Transform|Transform]]: cung cấp hướng nhìn trước khi tính hướng đi.
