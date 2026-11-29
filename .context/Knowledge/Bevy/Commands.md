---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Commands

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi nào dùng

`Commands` là tham số của system dùng để xếp các thay đổi đối với world, ví dụ tạo entity, thêm component hoặc thêm resource. Bevy áp dụng các thay đổi bị trì hoãn tại điểm áp dụng lệnh của schedule; không nên giả định dữ liệu đã đổi ngay tại dòng gọi `spawn`. Dùng nó khi system cần thay đổi cấu trúc world.

## Chuẩn bị chung

Cần Rust, Cargo và Bevy 0.20.1; các ví dụ độc lập, chạy bằng Cargo, không mở cửa sổ. Từ root dự án, tạo thư mục `tmp/bevy-learning/src`, và tạo `tmp/bevy-learning/Cargo.toml` như sau:

```toml
[package]
name = "bevy-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = "=0.20.1"
```

Trước mỗi ví dụ, copy toàn bộ code của ví dụ vào `tmp/bevy-learning/src/main.rs`. Có thể cần mạng nếu các dependency chưa có trên máy.

## Ví dụ 1 — Tạo một entity

Mục đích và kết quả dự kiến: Tạo một entity khi khởi động, sau lần cập nhật đếm được `1`.

```rust
use bevy::prelude::*;

#[derive(Component)]
struct BoxMarker;

fn setup(mut commands: Commands) {
    commands.spawn(BoxMarker);
}

fn main() {
    let mut app = App::new();
    app.add_systems(Startup, setup);
    app.update();
    let world = app.world_mut();
    let mut query = world.query::<&BoxMarker>();
    let boxes = query.iter(world);
    println!("{}", boxes.count());
}
```

Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.

**Thử gây lỗi compiler:** Bỏ `mut` khỏi tham số `commands` trong `setup`. Compiler báo không thể mượn biến bất biến để gọi `spawn` cần quyền sửa.

## Ví dụ 2 — Thêm dữ liệu dùng chung

Mục đích và kết quả dự kiến: Xếp lệnh thêm resource, sau cập nhật in `10`.

```rust
use bevy::prelude::*;

#[derive(Resource)]
struct Score(u32);

fn setup(mut commands: Commands) {
    commands.insert_resource(Score(10));
}

fn main() {
    let mut app = App::new();
    app.add_systems(Startup, setup);
    app.update();
    let world = app.world();
    let score = world.resource::<Score>();
    println!("{}", score.0);
}
```

Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.

**Thử gây lỗi compiler:** Bỏ `#[derive(Resource)]` khỏi `Score`. Compiler báo kiểu này không đáp ứng yêu cầu resource.

## Ví dụ 3 — Thêm thành phần vào entity vừa tạo

Mục đích và kết quả dự kiến: Gắn thêm dữ liệu sau khi tạo entity; sau cập nhật in `3`.

```rust
use bevy::prelude::*;

#[derive(Component)]
struct BoxMarker;

#[derive(Component)]
struct Health(u32);

fn setup(mut commands: Commands) {
    let mut entity = commands.spawn(BoxMarker);
    entity.insert(Health(3));
}

fn main() {
    let mut app = App::new();
    app.add_systems(Startup, setup);
    app.update();
    let world = app.world_mut();
    let mut query = world.query::<&Health>();
    for health in query.iter(world) {
        println!("{}", health.0);
    }
}
```

Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.

**Thử gây lỗi compiler:** Bỏ `mut` khỏi `entity`. Compiler từ chối gọi `insert` vì thao tác cần mượn mutable.

## Kiểm tra

Đã biên dịch và chạy từng ví dụ với Bevy 0.20.1 trong dự án tạm, dùng cấu hình `dynamic_linking` như dự án. Đã kiểm tra kết quả in ra; các ví dụ không kiểm tra đồ họa. Lệnh dùng `src/main.rs` ở trên chưa chạy nguyên văn.

## Liên hệ

- [[Knowledge/Bevy/ResMut|ResMut]] cho phép system sửa resource đã có; `Commands` có thể xếp lệnh thêm resource.

## Tự kiểm tra

1. Khi nào thay đổi được xếp qua `Commands` có thể quan sát được?
2. Sửa ví dụ 1 để tạo hai entity và đếm lại.
3. Tại sao bỏ `mut` ở tham số trong ví dụ 3 gây lỗi?
