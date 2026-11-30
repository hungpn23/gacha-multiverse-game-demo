---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# ResMut

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi nào dùng

`ResMut<T>` là tham số system cung cấp quyền truy cập có thể sửa resource `T` đã có trong world. Dùng khi system cần cập nhật dữ liệu dùng chung, chẳng hạn điểm hoặc kho hình học. Tham số này không tự tạo resource còn thiếu: phải đăng ký resource trước khi system chạy.

## Chuẩn bị chung

Cần Rust, Cargo và Bevy 0.20.1; ví dụ độc lập, chạy bằng Cargo, không mở cửa sổ. Từ root dự án, tạo thư mục `tmp/bevy-learning/src`, và tạo `tmp/bevy-learning/Cargo.toml` như sau:

```toml
[package]
name = "bevy-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = "=0.20.1"
```

Trước ví dụ, copy toàn bộ code của ví dụ vào `tmp/bevy-learning/src/main.rs`. Có thể cần mạng nếu các dependency chưa có trên máy.

## Ví dụ — Tăng điểm

Mục đích và kết quả dự kiến: Mỗi lần cập nhật tăng một điểm; hai lần in `2`.

```rust
use bevy::prelude::*;

#[derive(Resource)]
struct Score(u32);

fn add_point(mut score: ResMut<Score>) {
    score.0 += 1;
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Score(0));
    app.add_systems(Update, add_point);
    app.update();
    app.update();
    let world = app.world();
    let score = world.resource::<Score>();
    println!("{}", score.0);
}
```

Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.

**Thử gây lỗi compiler:** Bỏ `mut` khỏi tham số `score`; compiler không cho sửa giá trị qua biến bất biến.

## Kiểm tra

Đã biên dịch và chạy ví dụ với Bevy 0.20.1 trong dự án tạm, dùng cấu hình `dynamic_linking`. Đã kiểm tra kết quả in ra; ví dụ không kiểm tra đồ họa. Lệnh dùng `src/main.rs` ở trên chưa chạy nguyên văn.

## Liên hệ

- [[Knowledge/Bevy/Assets|Assets]] là kho mà code cảnh truy cập qua `ResMut` để thêm dữ liệu.
- [[Knowledge/Bevy/Commands|Commands]] có thể xếp lệnh thêm resource; `ResMut` sửa resource khi system chạy.
