---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# despawn

**Mức độ:** Chưa đánh giá.

`despawn` xóa một entity khỏi world. Với `Commands`, lời gọi xếp lệnh xóa; Bevy thực hiện lệnh tại điểm áp dụng các lệnh trì hoãn, nên không nên giả định entity đã biến mất ngay tại dòng gọi. Trong game, dùng nó khi nhân vật nhặt coin: coin không còn xuất hiện hoặc được tìm thấy trong các lượt cập nhật sau khi lệnh được áp dụng.

Nếu entity có quan hệ cha–con, việc xóa các entity liên quan phụ thuộc quan hệ và cấu hình của Bevy; các coin hiện tại không có con và ví dụ dưới đây không xét trường hợp đó. Không dùng entity đã bị xóa như thể nó vẫn còn; lỗi do entity không tồn tại là vấn đề lúc chạy, không phải compiler tự kiểm tra được.

## Chuẩn bị

Cần Rust, Cargo và Bevy **0.20.1**. Từ root repo, tạo thư mục `tmp/despawn-learning/src` và file `tmp/despawn-learning/Cargo.toml`:

```toml
[package]
name = "despawn-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }

[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

Mỗi ví dụ dưới đây là chương trình độc lập, không mở cửa sổ. Chép toàn bộ code của từng ví dụ vào `tmp/despawn-learning/src/main.rs`, rồi chạy `cargo run --manifest-path tmp/despawn-learning/Cargo.toml`. Cargo có thể cần tải dependency nếu máy chưa có.

## Ví dụ 1 — Xóa coin

Mục đích: sau một lần cập nhật, coin được xóa và số coin còn lại là `0`.

```rust
use bevy::prelude::*;

#[derive(Component)]
struct Coin;

fn remove_coins(mut commands: Commands, coins: Query<Entity, With<Coin>>) {
    for coin in &coins {
        let mut coin_commands = commands.entity(coin);
        coin_commands.despawn();
    }
}

fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn(Coin);
    app.add_systems(Update, remove_coins);
    app.update();
    let world = app.world_mut();
    let mut query = world.query::<&Coin>();
    let coins = query.iter(world);
    println!("Coin còn lại: {}", coins.count());
}
```

Chạy lệnh Cargo ở phần chuẩn bị. Kết quả dự kiến: `Coin còn lại: 0`.

**Thử lỗi compiler:** bỏ `mut` trong `let mut coin_commands`; gọi `despawn` cần quyền sửa. Bỏ `app.update()` vẫn biên dịch, nhưng system chưa chạy nên coin vẫn còn.

## Ví dụ 2 — Chỉ xóa coin ở gần

Mục đích: chỉ nhặt coin ở X = 0.5, giữ coin ở X = 3.0; đây là phép tính một trục được giản lược từ game.

```rust
use bevy::prelude::*;

#[derive(Component)]
struct Coin { x: f32 }

fn collect_nearby(mut commands: Commands, coins: Query<(Entity, &Coin)>) {
    for (entity, coin) in &coins {
        if coin.x > 0.8 { continue; }
        let mut coin_commands = commands.entity(entity);
        coin_commands.despawn();
    }
}

fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn(Coin { x: 0.5 });
    world.spawn(Coin { x: 3.0 });
    app.add_systems(Update, collect_nearby);
    app.update();
    let world = app.world_mut();
    let mut query = world.query::<&Coin>();
    for coin in query.iter(world) {
        println!("Coin còn ở X = {}", coin.x);
    }
}
```

Chạy lệnh Cargo ở phần chuẩn bị. Kết quả dự kiến: `Coin còn ở X = 3`.

**Thử lỗi compiler:** thay `x: 0.5` bằng `x: "0.5"`; dữ liệu chuỗi không khớp trường số. Đổi ngưỡng thành `5.0` vẫn biên dịch nhưng xóa cả hai coin: đây là kết quả sai ý định, không phải lỗi compiler.

## Ví dụ 3 — Xóa coin và cộng điểm

Mục đích: hai coin được nhặt, điểm tăng từ 0 lên 2; điểm trong ví dụ là dữ liệu dùng chung, chưa hiển thị trong cửa sổ.

```rust
use bevy::prelude::*;

#[derive(Component)]
struct Coin;

#[derive(Resource)]
struct Score { points: u32 }

fn collect(mut commands: Commands, coins: Query<Entity, With<Coin>>, mut score: ResMut<Score>) {
    for coin in &coins {
        let mut coin_commands = commands.entity(coin);
        coin_commands.despawn();
        score.points += 1;
    }
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Score { points: 0 });
    let world = app.world_mut();
    world.spawn(Coin);
    world.spawn(Coin);
    app.add_systems(Update, collect);
    app.update();
    let world = app.world();
    let score = world.resource::<Score>();
    println!("Điểm: {}", score.points);
}
```

Chạy lệnh Cargo ở phần chuẩn bị. Kết quả dự kiến: `Điểm: 2`.

**Thử lỗi compiler:** bỏ `#[derive(Resource)]`; `Score` không còn đáp ứng yêu cầu của `ResMut`. Nếu không đăng ký `Score`, code vẫn biên dịch nhưng system thiếu resource lúc chạy.

## Liên hệ

- [[Knowledge/Bevy/Commands|Commands]]: xếp lệnh xóa để Bevy áp dụng sau; hiểu thời điểm áp dụng giúp tránh nhầm entity đã biến mất ngay lập tức.
- [[Knowledge/Bevy/Query|Query]] và [[Knowledge/Bevy/With|With]]: chọn coin và lấy định danh của từng coin để xóa.
- [[Knowledge/Bevy/ResMut|ResMut]]: cho phép thay đổi điểm sau khi quyết định nhặt coin.
- [[Maps/Bevy foundations|Kiến thức nền Bevy]]: phần Entity giải thích định danh được dùng để chọn đối tượng cần xóa.

## Tự kiểm tra

1. Sau khi gọi `despawn` qua `Commands`, vì sao không nên giả định coin đã biến mất ngay tại dòng đó?
2. Sửa ví dụ 2 để nhặt coin trong phạm vi X từ -0.8 đến 0.8.
3. Nếu xóa hai coin trong ví dụ 3, vì sao điểm tăng hai lần?

Đã kiểm tra cả ba ví dụ bằng `cargo check` với Bevy 0.20.1; chưa chạy xong để xác nhận kết quả in ra. Các ví dụ chỉ kiểm tra dữ liệu trong bộ nhớ; không kiểm tra hiển thị hoặc thao tác trong game.
