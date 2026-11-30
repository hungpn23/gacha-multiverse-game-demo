---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# despawn

**Mức độ:** Chưa đánh giá.

`despawn` xóa một entity khỏi world. Với `Commands`, lời gọi xếp lệnh xóa; Bevy thực hiện lệnh tại điểm áp dụng các lệnh trì hoãn, nên không nên giả định entity đã biến mất ngay tại dòng gọi. Ví dụ, dùng nó khi nhân vật nhặt coin: coin không còn xuất hiện hoặc được tìm thấy trong các lượt cập nhật sau khi lệnh được áp dụng.

Nếu entity có quan hệ cha–con, việc xóa các entity liên quan phụ thuộc quan hệ và cấu hình của Bevy; các coin trong ví dụ dưới đây không có con nên không xét trường hợp đó. Không dùng entity đã bị xóa như thể nó vẫn còn; lỗi do entity không tồn tại là vấn đề lúc chạy, không phải compiler tự kiểm tra được.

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

Ví dụ dưới đây là chương trình độc lập, không mở cửa sổ. Chép toàn bộ code của ví dụ vào `tmp/despawn-learning/src/main.rs`, rồi chạy `cargo run --manifest-path tmp/despawn-learning/Cargo.toml`. Cargo có thể cần tải dependency nếu máy chưa có.

## Ví dụ — Xóa coin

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

## Liên hệ

- [[Knowledge/Bevy/Commands|Commands]]: xếp lệnh xóa để Bevy áp dụng sau; hiểu thời điểm áp dụng giúp tránh nhầm entity đã biến mất ngay lập tức.
- [[Knowledge/Bevy/Query|Query]] và [[Knowledge/Bevy/With|With]]: chọn coin và lấy định danh của từng coin để xóa.
- [[Knowledge/Bevy/ResMut|ResMut]]: cho phép thay đổi điểm sau khi quyết định nhặt coin.
- [[Maps/Bevy foundations|Kiến thức nền Bevy]]: phần Entity giải thích định danh được dùng để chọn đối tượng cần xóa.
