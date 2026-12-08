---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# SystemSet

**Mức độ** — Chưa đánh giá.

## Định nghĩa

`SystemSet` đặt tên cho một nhóm system trong một schedule. Gắn system vào nhóm bằng `.in_set(...)`, rồi dùng `configure_sets(...)` để cấu hình thứ tự hoặc điều kiện chạy cho cả nhóm. Chẳng hạn, nếu nhóm `Carry` chạy trước nhóm `Camera`, các system của `Camera` sẽ chạy sau các system của `Carry` trong lượt cập nhật đó. Nếu cần thứ tự giữa hai system cùng nhóm thì khai báo riêng quan hệ đó.

Trong game, `ride_logs` cập nhật X của nhân vật còn `adjust_camera` đọc X để tính đích bám. Hai system đều chạy sau di chuyển của người chơi. Muốn camera đọc X mới trong cùng lượt thì cần quy định cho cập nhật trên gỗ chạy trước camera. Ví dụ bên dưới giữ đúng quan hệ đọc và ghi này, giản lược khúc gỗ thành một lần tăng X và camera thành một dòng in.

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo, chạy `mkdir -p tmp/system-set-learning/src`, rồi lưu cấu hình sau vào `tmp/system-set-learning/Cargo.toml`.

```toml
[package]
name = "system-set-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

## Ví dụ

Chép toàn bộ code vào `tmp/system-set-learning/src/main.rs`. Ví dụ đăng ký camera trước để thấy kết quả phụ thuộc thứ tự giữa hai nhóm đã khai báo.

```rust
use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum FrameStep {
    Carry,
    Camera,
}

#[derive(Resource)]
struct PlayerX(i32);

fn carry_player(mut player_x: ResMut<PlayerX>) {
    player_x.0 += 2;
}

fn follow_player(player_x: Res<PlayerX>) {
    println!("Camera đọc X = {}", player_x.0);
}

fn main() {
    let mut app = App::new();

    app.insert_resource(PlayerX(10));
    app.add_systems(Update, follow_player.in_set(FrameStep::Camera));
    app.add_systems(Update, carry_player.in_set(FrameStep::Carry));
    app.configure_sets(Update, (FrameStep::Carry, FrameStep::Camera).chain());
    app.update();
}
```

Chạy `cargo run --manifest-path tmp/system-set-learning/Cargo.toml`. Sau một lượt cập nhật, kết quả là `Camera đọc X = 12`.

## Thử thay đổi

- Bỏ `SystemSet` khỏi `#[derive(...)]` trên `FrameStep`. Compiler báo `FrameStep` không đáp ứng `SystemSet` ở `.in_set(...)` vì enum này chưa được khai báo là nhãn nhóm system.
- Đảo hai nhóm trong `.chain()` thành `(FrameStep::Camera, FrameStep::Carry)`. Chương trình vẫn biên dịch và in `Camera đọc X = 10` vì camera đọc trước khi nhân vật được đẩy.
- Bỏ dòng `configure_sets(...)`. Hai nhóm vẫn hợp lệ. Thứ tự đọc và ghi lúc này không được ràng buộc, nên một lượt chạy tình cờ in `12` vẫn chưa chứng minh thứ tự.

## Kiểm tra

Đã chạy ví dụ trong một dự án tạm với Bevy 0.20.1 và profile dev của repo. Thứ tự ban đầu cho X = 12, thứ tự đảo ngược cho X = 10. Khi bỏ `SystemSet` trong `derive`, Cargo báo `E0277` tại `.in_set(...)`. Đây là ví dụ chạy một lượt bằng `app.update()` và in tọa độ ra terminal.

## Liên hệ

- [[Knowledge/Bevy/Update|Update]] là schedule chứa hai nhóm trong ví dụ.
- [[Knowledge/Bevy/IntoScheduleConfigs|IntoScheduleConfigs]] cung cấp `.in_set(...)` và các cách cấu hình thứ tự.
- [[Knowledge/Bevy/before|before]] quy định một system hoặc một nhóm chạy trước đích đã chỉ định.
- [[Knowledge/Bevy/Game state|Game state]] giải thích điều kiện `in_state(...)` mà game đang dùng cho từng system lúc chơi.
