---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# With

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`With<T>` là bộ lọc chọn entity có component `T`, thường đi cùng `Query` hoặc `Single`. Trong game, `With<PrimaryWindow>` lọc cửa sổ chính trước khi đọc hay sửa dữ liệu chuột. Nó lọc sự hiện diện, không cung cấp trực tiếp giá trị của `T`. Các ví dụ tạo dữ liệu giả, không mở cửa sổ.

## Chuẩn bị chung

Cần Rust, Cargo và Bevy **0.20.1**. Từ root dự án, tạo thư mục và file cấu hình bằng các lệnh:

```sh
mkdir -p tmp/game-knowledge/src
cat > tmp/game-knowledge/Cargo.toml <<'TOML'
[package]
name = "game-knowledge"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
TOML
```

Mỗi ví dụ bên dưới là chương trình độc lập: chép toàn bộ code vào `tmp/game-knowledge/src/main.rs`, rồi chạy lệnh ghi dưới ví dụ. Cần dependency đã tải hoặc kết nối mạng. Các ví dụ mô phỏng phần logic liên quan, không mở cửa sổ đồ họa.

## Ví dụ 1 — Chọn đúng cửa sổ

Mục đích: Bỏ qua một cửa sổ phụ.

```rust
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
fn show(window: Single<&Window, With<PrimaryWindow>>) { println!("{}", window.focused); }
fn main() {
    let mut app = App::new();
    let mut window = Window::default();
    window.focused = true;
    let world = app.world_mut();
    world.spawn((window, PrimaryWindow));
    world.spawn(Window::default());
    app.add_systems(Update, show);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
true
```

**Thử lỗi compiler:** Thay `With<PrimaryWindow>` bằng `With<true>`: With nhận kiểu.

## Ví dụ 2 — Chỉ đếm vật được đánh dấu

Mục đích: Mô phỏng chọn khối xoay trong cảnh.

```rust
use bevy::prelude::*;
#[derive(Component)]
struct RotatingBox;
fn count(boxes: Query<&Transform, With<RotatingBox>>) {
    let matching_boxes = boxes.iter();
    println!("{}", matching_boxes.count());
}
fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn((Transform::default(), RotatingBox));
    world.spawn(Transform::default());
    app.add_systems(Update, count);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
1
```

**Thử lỗi compiler:** Bỏ `#[derive(Component)]` khỏi RotatingBox: không dùng được làm bộ lọc component.

## Ví dụ 3 — Không khớp vẫn chạy với Query

Mục đích: Không có khối xoay thì số lượng bằng 0.

```rust
use bevy::prelude::*;
#[derive(Component)]
struct RotatingBox;
fn count(boxes: Query<&Transform, With<RotatingBox>>) {
    let matching_boxes = boxes.iter();
    println!("{}", matching_boxes.count());
}
fn main() {
    let mut app = App::new();
    app.add_systems(Update, count);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
0
```

**Thử lỗi compiler:** Đổi `With<RotatingBox>` thành `With<42>`: 42 không phải kiểu.

## Kiểm tra và giới hạn

Các ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/Query|Query]]: có thể kết hợp với With để chỉ lấy entity có component nhất định.
- [[Knowledge/Bevy/Single|Single]]: có thể dùng With để chọn đúng một cửa sổ chính.
- [[Knowledge/Bevy/PrimaryWindow|PrimaryWindow]]: là dấu mà With dùng để chọn cửa sổ chính.

## Tự kiểm tra

1. `With` phục vụ bước nào trong logic của game?
2. Chọn một ví dụ, dự đoán điều xảy ra nếu đổi dữ liệu liên quan rồi chạy lại.
3. Phân biệt lỗi compiler với trường hợp chạy được nhưng hành vi không đúng mong muốn.
