---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Res

**Mức độ:** Chưa đánh giá.

`Res<T>` cho system đọc resource kiểu `T` dùng chung. Dùng khi system cần đọc dữ liệu toàn cục đã được thêm vào ứng dụng; `Res` không cấp quyền sửa resource. Resource bắt buộc phải tồn tại khi system chạy.

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo tạo `tmp/res-learning/src` và `tmp/res-learning/Cargo.toml`:

```toml
[package]
name = "res-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Với ví dụ, chép code vào `tmp/res-learning/src/main.rs`, chạy lệnh dưới ví dụ. Ví dụ độc lập và không mở cửa sổ; Cargo có thể cần tải dependency.

## Ví dụ — Đọc dữ liệu dùng chung

```rust
use bevy::prelude::*;

#[derive(Resource)]
struct Score(i32);

fn show(score: Res<Score>) {
    println!("{}", score.0);
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Score(5));
    app.add_systems(Update, show);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/res-learning/Cargo.toml`. Kết quả: `5`.

**Thử lỗi compiler:** bỏ `#[derive(Resource)]`; `Score` không đáp ứng yêu cầu resource.

## Kiểm tra và liên hệ

Chưa chạy riêng ví dụ hoặc kiểm tra lệnh với đường dẫn ở trên. API được đối chiếu với Bevy 0.20.1; ví dụ không kiểm tra đồ họa.

- [[Knowledge/Bevy/ResMut|ResMut]]: cấp quyền sửa resource; dùng khi cần thay đổi dữ liệu.
- [[Knowledge/Bevy/Time|Time]]: resource về thời gian có thể được đọc bằng `Res`.
- [[Maps/Bevy foundations|Kiến thức nền Bevy]]: giải thích resource và system ở mức nhập môn.
