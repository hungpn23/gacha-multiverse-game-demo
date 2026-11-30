---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Without

**Mức độ:** Chưa đánh giá.

`Without<T>` là bộ lọc chỉ chọn entity **không có** component `T`. Nó không trả dữ liệu của `T`; nó quyết định entity nào phù hợp. Ví dụ, phần đuổi theo đọc vị trí entity có `Player` nhưng không có `Enemy`, còn phần di chuyển sửa vị trí entity có `Enemy`. Nhờ hai tập không giao nhau, Bevy có thể xác định cùng một vị trí không vừa bị đọc qua tham số này vừa bị sửa qua tham số kia.

`Without` không đảm bảo có đúng một kết quả. Nếu dùng cùng `Single`, vẫn phải có đúng một entity thỏa tất cả bộ lọc. Một entity vừa có `Player` vừa có `Enemy` sẽ bị loại khỏi phía chọn nhân vật.

## Chuẩn bị

Cần Rust, Cargo và Bevy **0.20.1**. Từ root repo tạo thư mục `tmp/without-learning/src` và `tmp/without-learning/Cargo.toml`:

```toml
[package]
name = "without-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }

[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

Ví dụ là một chương trình độc lập, không mở cửa sổ: chép code vào `tmp/without-learning/src/main.rs` rồi chạy `cargo run --manifest-path tmp/without-learning/Cargo.toml`. Cargo có thể cần tải dependency. Ví dụ giản lược vị trí thành một con số, không vẽ hay điều khiển game.

## Ví dụ — Loại kẻ địch khỏi danh sách nhân vật

Ví dụ tạo một nhân vật và một kẻ địch. Sau khi lọc, chỉ vị trí nhân vật được in: `Nhân vật ở: 5`.

```rust
use bevy::prelude::*;

#[derive(Component)]
struct Player;
#[derive(Component)]
struct Enemy;
#[derive(Component)]
struct Position(i32);

fn show_players(players: Query<&Position, (With<Player>, Without<Enemy>)>) {
    for player in &players {
        println!("Nhân vật ở: {}", player.0);
    }
}

fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn((Player, Position(5)));
    world.spawn((Enemy, Position(2)));
    app.add_systems(Update, show_players);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/without-learning/Cargo.toml`.

**Thử lỗi compiler:** bỏ `#[derive(Component)]` khỏi `Enemy`; `Without<Enemy>` yêu cầu một component. Nếu chỉ bỏ `Without<Enemy>` ở ví dụ này thì vẫn biên dịch; với dữ liệu trên kết quả cũng không đổi vì nhân vật vốn không có `Enemy`.

## Liên quan

- [[Knowledge/Bevy/With|With]]: chọn entity **có** component, thường kết hợp với `Without`.
- [[Knowledge/Bevy/Query|Query]]: truy cập dữ liệu của các entity phù hợp với bộ lọc.
- [[Knowledge/Bevy/Single|Single]]: yêu cầu đúng một kết quả sau khi lọc; không thay thế `Without` khi cần chứng minh hai tập tách nhau.
- [[Knowledge/Rust/Borrowing|Borrowing]]: khái niệm đọc và sửa dữ liệu có liên quan; kiểm tra xung đột của các tham số Bevy là kiểm tra lúc chạy của Bevy, không phải cùng một bước với kiểm tra compiler của Rust.
