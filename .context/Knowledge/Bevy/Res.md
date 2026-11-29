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

Với từng ví dụ, chép code vào `tmp/res-learning/src/main.rs`, chạy lệnh dưới ví dụ. Ví dụ độc lập và không mở cửa sổ; Cargo có thể cần tải dependency.

## Ví dụ 1 — Đọc dữ liệu dùng chung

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

## Ví dụ 2 — Hai system cùng đọc

```rust
use bevy::prelude::*;

#[derive(Resource)]
struct Score(i32);

fn first(score: Res<Score>) { println!("A: {}", score.0); }
fn second(score: Res<Score>) { println!("B: {}", score.0); }

fn main() {
    let mut app = App::new();
    app.insert_resource(Score(7));
    app.add_systems(Update, (first, second));
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/res-learning/Cargo.toml`. Kết quả: `A: 7` và `B: 7`, thứ tự không được đảm bảo.

**Thử lỗi compiler:** thay `Score(7)` bằng `Score("7")`; giá trị cần số nguyên.

## Ví dụ 3 — Đọc hai resource

```rust
use bevy::prelude::*;

#[derive(Resource)]
struct Score(i32);
#[derive(Resource)]
struct Bonus(i32);

fn show(score: Res<Score>, bonus: Res<Bonus>) {
    println!("{}", score.0 + bonus.0);
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Score(4));
    app.insert_resource(Bonus(3));
    app.add_systems(Update, show);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/res-learning/Cargo.toml`. Kết quả: `7`. Xóa dòng thêm `Bonus` gây lỗi khi system chạy, không phải lỗi compiler.

**Thử lỗi compiler:** đổi `Bonus(3)` thành `Bonus("3")`; tham số cần số nguyên.

## Kiểm tra và liên hệ

Chưa chạy riêng các ví dụ hoặc kiểm tra lệnh với đường dẫn ở trên. API được đối chiếu với Bevy 0.20.1; các ví dụ không kiểm tra đồ họa.

- [[Knowledge/Bevy/ResMut|ResMut]]: cấp quyền sửa resource; dùng khi cần thay đổi dữ liệu.
- [[Knowledge/Bevy/Time|Time]]: resource về thời gian có thể được đọc bằng `Res`.
- [[Maps/Bevy foundations|Kiến thức nền Bevy]]: giải thích resource và system ở mức nhập môn.

## Tự kiểm tra

1. Khi nào dùng `Res` thay vì `ResMut`?
2. Điều gì xảy ra nếu resource bắt buộc chưa được thêm khi system chạy?
