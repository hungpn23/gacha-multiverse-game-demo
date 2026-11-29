---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Query

**Mức độ:** Chưa đánh giá.

`Query` cho system truy cập dữ liệu của các entity phù hợp với yêu cầu. Dùng khi cần tìm những đối tượng có component cụ thể và đọc hoặc sửa dữ liệu của chúng. Một query có thể không khớp đối tượng nào; điều đó không tự tạo lỗi compiler.

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo tạo `tmp/query-learning/src` và `tmp/query-learning/Cargo.toml`:

```toml
[package]
name = "query-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Với từng ví dụ, chép code vào `tmp/query-learning/src/main.rs`, chạy lệnh ngay dưới ví dụ. Ví dụ độc lập và không mở cửa sổ; Cargo có thể cần tải dependency.

## Ví dụ 1 — Đọc component

```rust
use bevy::prelude::*;

#[derive(Component)]
struct Health(i32);

fn show(query: Query<&Health>) {
    for health in &query { println!("{}", health.0); }
}

fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn(Health(10));
    app.add_systems(Update, show);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/query-learning/Cargo.toml`. Kết quả: `10`.

**Thử lỗi compiler:** bỏ `#[derive(Component)]`; `Health` không đáp ứng yêu cầu component.

## Ví dụ 2 — Sửa component

```rust
use bevy::prelude::*;

#[derive(Component)]
struct Health(i32);

fn heal(mut query: Query<&mut Health>) {
    for mut health in &mut query { health.0 += 1; }
}

fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    let entity = world.spawn(Health(10));
    let entity = entity.id();
    app.add_systems(Update, heal);
    app.update();
    let world = app.world();
    let Some(health) = world.get::<Health>(entity) else { return };
    println!("{}", health.0);
}
```

Chạy: `cargo run --manifest-path tmp/query-learning/Cargo.toml`. Kết quả: `11`.

**Thử lỗi compiler:** đổi `Query<&mut Health>` thành `Query<&Health>`; dữ liệu chỉ đọc không thể tăng `health.0`.

## Ví dụ 3 — Chọn đối tượng có đủ hai component

```rust
use bevy::prelude::*;

#[derive(Component)]
struct Health(i32);
#[derive(Component)]
struct Player;

fn show(query: Query<(&Health, &Player)>) {
    for (health, _) in &query { println!("{}", health.0); }
}

fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn((Health(10), Player));
    world.spawn(Health(99));
    app.add_systems(Update, show);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/query-learning/Cargo.toml`. Kết quả: chỉ in `10`, vì đối tượng thứ hai thiếu `Player`.

**Thử lỗi compiler:** bỏ `#[derive(Component)]` khỏi `Player`; `Player` không phải component hợp lệ.

## Kiểm tra và liên hệ

Chưa chạy riêng các ví dụ hoặc kiểm tra lệnh với đường dẫn ở trên. API được đối chiếu với Bevy 0.20.1; các ví dụ không kiểm tra đồ họa.

- [[Maps/Bevy foundations|Kiến thức nền Bevy]]: giới thiệu entity, component và system; nên đọc để hiểu dữ liệu được chọn.
- [[Knowledge/Bevy/Transform|Transform]]: query có thể truy cập dữ liệu vị trí và hướng của các đối tượng phù hợp.

## Tự kiểm tra

1. Query ví dụ 3 chọn những đối tượng có các component nào?
2. Khi nào cần quyền sửa thay vì chỉ đọc dữ liệu?
