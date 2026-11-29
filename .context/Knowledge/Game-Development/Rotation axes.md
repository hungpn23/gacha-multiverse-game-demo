---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
# Trục quay của cảnh và của vật

**Mức độ:** Chưa đánh giá.

Một vật trong cảnh có thể có các trục riêng xoay cùng với nó. Hãy tưởng tượng ông đứng trong phòng: trục dọc của căn phòng giữ nguyên, còn hướng sang phải của ông đổi khi ông quay người.

Trong Bevy 0.20.1, `rotate_y` quay quanh trục Y của hệ tọa độ cha; khi đối tượng không có cha, đó là trục Y của cảnh. `rotate_local_x` quay quanh trục X riêng của đối tượng, trục này đi theo hướng xoay hiện tại. Dùng trục Y của cảnh cho nhìn ngang và trục X riêng cho ngẩng/cúi giúp camera tiếp tục cúi theo hướng nó đang nhìn sau khi quay ngang. Cả hai nhận góc tính bằng radian.

Hai phép quay lần lượt có thể cho kết quả khác khi đổi thứ tự. Những ví dụ dưới chỉ in kết quả tính toán; không mở cửa sổ và không quan sát camera thật.

## Chuẩn bị

Cần Rust, Cargo và Bevy **0.20.1**. Từ root repo, tạo `tmp/rotation-learning/src` và file `tmp/rotation-learning/Cargo.toml`:

```toml
[package]
name = "rotation-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Với mỗi ví dụ độc lập, chép code vào `tmp/rotation-learning/src/main.rs` rồi chạy lệnh ngay bên dưới. Cargo có thể cần tải dependency.

## Ví dụ 1 — Hướng nhìn ban đầu

```rust
use bevy::prelude::*;

fn main() {
    let transform = Transform::default();
    let forward = transform.forward();
    println!("{}", forward.z < -0.99);
}
```

Chạy: `cargo run --manifest-path tmp/rotation-learning/Cargo.toml`. Kết quả dự kiến: `true`; hướng nhìn mặc định gần hướng Z âm.

**Thử lỗi compiler:** đổi `forward.z` thành `forward.missing`; trường đó không tồn tại.

## Ví dụ 2 — Quay ngang theo trục đứng

```rust
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

fn main() {
    let mut transform = Transform::default();
    transform.rotate_y(-FRAC_PI_2);
    let forward = transform.forward();
    println!("{}", forward.x > 0.99);
}
```

Chạy: `cargo run --manifest-path tmp/rotation-learning/Cargo.toml`. Kết quả dự kiến: `true`; hướng nhìn chuyển gần sang X dương.

**Thử lỗi compiler:** bỏ `mut` khỏi `transform`; không thể sửa hướng của giá trị bất biến.

## Ví dụ 3 — So sánh trục X riêng với trục X của cảnh

```rust
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

fn main() {
    let mut local = Transform::default();
    local.rotate_y(-FRAC_PI_2);
    local.rotate_local_x(FRAC_PI_2);
    let local_forward = local.forward();

    let mut parent = Transform::default();
    parent.rotate_y(-FRAC_PI_2);
    parent.rotate_x(FRAC_PI_2);
    let parent_forward = parent.forward();
    let parent_vertical = parent_forward.y.abs();

    println!("{} {}", local_forward.y > 0.99, parent_vertical < 0.01);
}
```

Chạy: `cargo run --manifest-path tmp/rotation-learning/Cargo.toml`. Kết quả dự kiến: `true true`: sau khi nhìn sang phải, quay quanh X riêng làm hướng nhìn đi lên; quay quanh X của cảnh trong tình huống này không làm hướng nhìn đi lên đáng kể. Chọn sai trục có thể cho hướng nhìn sai lúc chạy mà không gây lỗi compiler.

**Thử lỗi compiler:** thay `FRAC_PI_2` bằng `"90"` trong `rotate_x`; phương thức cần góc dạng số.

## Kiểm tra và liên hệ

Đã biên dịch và chạy ba ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm; kết quả đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/rotation-learning`. Mô tả trục được đối chiếu mã Bevy 0.20.1; ví dụ không kiểm tra cửa sổ đồ họa.

- [[Knowledge/Bevy/Transform|Transform]]: chứa hướng của đối tượng; các ví dụ thay đổi hướng đó.
- [[Knowledge/Game-Development/3D coordinates|Tọa độ 3D]]: nền tảng để phân biệt các trục X, Y, Z.
- [[Knowledge/Game-Development/Radian|Radian]]: đơn vị của góc truyền vào phép quay.

## Tự kiểm tra

1. Nếu vật có cha, `rotate_y` dùng trục Y của ai?
2. Vì sao khi đã quay ngang, trục X riêng có thể khác trục X của cảnh?
3. Thử đổi thứ tự hai phép quay trong ví dụ 3 và so sánh hướng nhìn.
