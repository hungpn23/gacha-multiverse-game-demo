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

## Ví dụ 1 — Tăng điểm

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

## Ví dụ 2 — Điều chỉnh máu

Mục đích và kết quả dự kiến: Một lần cập nhật giảm máu từ 100 xuống `90`.

```rust
use bevy::prelude::*;

#[derive(Resource)]
struct Health { current: u32 }

fn take_damage(mut health: ResMut<Health>) {
    health.current -= 10;
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Health { current: 100 });
    app.add_systems(Update, take_damage);
    app.update();
    let world = app.world();
    let health = world.resource::<Health>();
    println!("{}", health.current);
}
```

Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.

**Thử gây lỗi compiler:** Xóa `#[derive(Resource)]`; compiler từ chối dùng `Health` làm resource. Nếu giữ nguyên kiểu nhưng bỏ `app.insert_resource`, ứng dụng báo lỗi lúc chạy khi system yêu cầu resource còn thiếu.

## Ví dụ 3 — Thêm hình học vào kho

Mục đích và kết quả dự kiến: System thêm một hình vào kho; sau cập nhật in `1`.

```rust
use bevy::prelude::*;

fn add_mesh(mut meshes: ResMut<Assets<Mesh>>) {
    meshes.add(Cuboid::default());
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>();
    app.add_systems(Startup, add_mesh);
    app.update();
    let world = app.world();
    let meshes = world.resource::<Assets<Mesh>>();
    println!("{}", meshes.len());
}
```

Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.

**Thử gây lỗi compiler:** Đổi `Assets<Mesh>` trong tham số thành `Assets<StandardMaterial>`; compiler không chấp nhận thêm `Cuboid` vào kho vật liệu.

## Kiểm tra

Đã biên dịch và chạy từng ví dụ với Bevy 0.20.1 trong dự án tạm, dùng cấu hình `dynamic_linking` như dự án. Đã kiểm tra kết quả in ra; các ví dụ không kiểm tra đồ họa. Lệnh dùng `src/main.rs` ở trên chưa chạy nguyên văn.

## Liên hệ

- [[Knowledge/Bevy/Assets|Assets]] là kho mà code cảnh truy cập qua `ResMut` để thêm dữ liệu.
- [[Knowledge/Bevy/Commands|Commands]] có thể xếp lệnh thêm resource; `ResMut` sửa resource khi system chạy.

## Tự kiểm tra

1. Vì sao phải đăng ký resource trước khi system dùng `ResMut`?
2. Sửa ví dụ 1 để tăng điểm 5 lần rồi tính kết quả.
3. Việc thiếu resource gây lỗi lúc nào và khác lỗi kiểu dữ liệu ra sao?
