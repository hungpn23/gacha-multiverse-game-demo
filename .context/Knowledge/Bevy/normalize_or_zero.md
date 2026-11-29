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

Mỗi ví dụ bên dưới là chương trình độc lập: chép toàn bộ code vào `tmp/game-knowledge/src/main.rs`, rồi chạy lệnh ghi dưới ví dụ. Cần dependency đã tải hoặc kết nối mạng. Các ví dụ mô phỏng phần logic liên quan, không mở cửa sổ đồ họa.

## Ví dụ 1 — Đi chéo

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

## Ví dụ 2 — Không bấm phím

Mục đích: Hướng 0 vẫn là 0.

```rust
use bevy::prelude::Vec3;
fn main() {
    let direction = Vec3::ZERO;
    let normalized = direction.normalize_or_zero();
    println!("{} {} {}", normalized.x, normalized.y, normalized.z);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
0 0 0
```

**Thử lỗi compiler:** Thay Vec3::ZERO bằng Vec3::MISSING: hằng đó không tồn tại.

## Ví dụ 3 — Nhìn lên nhưng đi ngang

Mục đích: Bỏ Y rồi đưa hướng mặt đất về độ dài 1.

```rust
use bevy::prelude::Vec3;
fn main() {
    let look = Vec3::new(0.0, 0.8, -0.6);
    let ground = Vec3::new(look.x, 0.0, look.z);
    let forward = ground.normalize_or_zero();
    println!("{} {} {}", forward.x, forward.y, forward.z);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
0 0 -1
```

**Thử lỗi compiler:** Bỏ một đối số của Vec3::new: hàm cần đủ x, y, z.

## Kiểm tra và giới hạn

Các ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/Vec3|Vec3]]: là kiểu hướng di chuyển được chuẩn hóa trong game.
- [[Knowledge/Bevy/Transform|Transform]]: cung cấp hướng nhìn trước khi tính hướng đi.

## Tự kiểm tra

1. `normalize_or_zero` phục vụ bước nào trong logic của game?
2. Chọn một ví dụ, dự đoán điều xảy ra nếu đổi dữ liệu liên quan rồi chạy lại.
3. Phân biệt lỗi compiler với trường hợp chạy được nhưng hành vi không đúng mong muốn.
