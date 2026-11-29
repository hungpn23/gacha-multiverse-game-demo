---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Without

**Mức độ:** Chưa đánh giá.

`Without<T>` là bộ lọc chỉ chọn entity **không có** component `T`. Nó không trả dữ liệu của `T`; nó quyết định entity nào phù hợp. Trong game, phần đuổi theo đọc vị trí entity có `Player` nhưng không có `Enemy`, còn phần di chuyển sửa vị trí entity có `Enemy`. Nhờ hai tập không giao nhau, Bevy có thể xác định cùng một vị trí không vừa bị đọc qua tham số này vừa bị sửa qua tham số kia.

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

Mỗi ví dụ là một chương trình độc lập, không mở cửa sổ: chép code vào `tmp/without-learning/src/main.rs` rồi chạy `cargo run --manifest-path tmp/without-learning/Cargo.toml`. Cargo có thể cần tải dependency. Các ví dụ giản lược vị trí thành một con số, không vẽ hay điều khiển game.

## Ví dụ 1 — Loại kẻ địch khỏi danh sách nhân vật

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

## Ví dụ 2 — Đọc nhân vật và sửa kẻ địch

Đây là bản giản lược cách game chọn hai tập entity: nhân vật ở vị trí 5, kẻ địch ở 2. Kết quả dự kiến: `Kẻ địch ở: 5`.

```rust
use bevy::prelude::*;

#[derive(Component)]
struct Player;
#[derive(Component)]
struct Enemy;
#[derive(Component)]
struct Position(i32);

fn chase(
    player: Single<&Position, (With<Player>, Without<Enemy>)>,
    mut enemies: Query<&mut Position, With<Enemy>>,
) {
    for mut enemy in &mut enemies {
        enemy.0 = player.0;
        println!("Kẻ địch ở: {}", enemy.0);
    }
}

fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn((Player, Position(5)));
    world.spawn((Enemy, Position(2)));
    app.add_systems(Update, chase);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/without-learning/Cargo.toml`.

**Thử lỗi compiler:** bỏ `mut` khỏi `enemies`; không thể duyệt query cần quyền sửa. Nếu chỉ bỏ `Without<Enemy>`, code vẫn biên dịch nhưng Bevy phát hiện hai tham số có thể cùng truy cập `Position` theo cách xung đột khi khởi tạo system: đây là lỗi lúc chạy, không phải lỗi compiler.

Đã thử bỏ `Without<Enemy>` khỏi ví dụ này với Bevy 0.20.1: chương trình biên dịch, sau đó dừng với `error[B0001]` khi chạy. Thêm lại bộ lọc thì chạy được và in `Kẻ địch ở: 5`. Phép thử này dùng ví dụ giản lược, không thay đổi code game.

Trong `src/enemy.rs`, `Without<Enemy>` loại entity kẻ địch khỏi tập được đọc như nhân vật; query còn lại chỉ sửa entity có `Enemy`. Điều này nói về **entity được truy cập**, không cấm nhân vật và kẻ địch đứng cùng một tọa độ.

## Ví dụ 3 — Entity có cả hai dấu bị loại

Một entity có cả `Player` và `Enemy`; bộ lọc cần `Player` nhưng loại `Enemy`, nên kết quả dự kiến là `Số nhân vật phù hợp: 1`.

```rust
use bevy::prelude::*;

#[derive(Component)]
struct Player;
#[derive(Component)]
struct Enemy;

fn count_players(players: Query<&Player, Without<Enemy>>) {
    let mut count = 0;
    for _ in &players { count += 1; }
    println!("Số nhân vật phù hợp: {count}");
}

fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn(Player);
    world.spawn((Player, Enemy));
    app.add_systems(Update, count_players);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/without-learning/Cargo.toml`.

**Thử lỗi compiler:** thay `Without<Enemy>` bằng `Without<u32>`; `u32` không phải component được khai báo cho query. Nếu bỏ `Without<Enemy>`, chương trình vẫn chạy nhưng đếm cả hai entity.

## Liên quan

- [[Knowledge/Bevy/With|With]]: chọn entity **có** component, thường kết hợp với `Without`.
- [[Knowledge/Bevy/Query|Query]]: truy cập dữ liệu của các entity phù hợp với bộ lọc.
- [[Knowledge/Bevy/Single|Single]]: yêu cầu đúng một kết quả sau khi lọc; không thay thế `Without` khi cần chứng minh hai tập tách nhau.
- [[Knowledge/Rust/Borrowing|Borrowing]]: khái niệm đọc và sửa dữ liệu có liên quan; kiểm tra xung đột của các tham số Bevy là kiểm tra lúc chạy của Bevy, không phải cùng một bước với kiểm tra compiler của Rust.

## Tự kiểm tra

1. Một entity có cả `Player` và `Enemy` có được chọn bởi `(With<Player>, Without<Enemy>)` không?
2. Vì sao `With<Player>` một mình không chứng minh tập nhân vật tách khỏi tập kẻ địch?
3. Bỏ `Without` trong ví dụ 2 gây lỗi ở bước biên dịch hay khi chạy ứng dụng?

Đã biên dịch và chạy ba ví dụ với Bevy 0.20.1, kết quả đúng như dự kiến; đã chạy biến thể gây lỗi runtime ở ví dụ 2. Chưa chạy các biến thể gây lỗi compiler; các ví dụ không kiểm tra đồ họa.
