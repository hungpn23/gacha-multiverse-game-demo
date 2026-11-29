---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# PrimaryWindow

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`PrimaryWindow` là component đánh dấu cửa sổ chính. Game dùng nó để chọn đúng cửa sổ khi đọc trạng thái và điều khiển chuột. Việc có nhãn này không tự đảm bảo dữ liệu khác cùng tồn tại, cũng không tự tạo cửa sổ hệ điều hành. Ví dụ tạo dữ liệu cửa sổ trong bộ nhớ, không mở cửa sổ thật.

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

## Ví dụ 1 — Nhận biết cửa sổ chính

Mục đích: Tạo một đối tượng có dấu cửa sổ chính.

```rust
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
fn main() {
    let mut world = World::new();
    let created = world.spawn((Window::default(), PrimaryWindow));
    let entity = created.id();
    let primary = world.get::<PrimaryWindow>(entity);
    println!("{}", primary.is_some());
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
true
```

**Thử lỗi compiler:** Đổi `PrimaryWindow` thành `PrimaryWindow()`; đây là unit struct.

## Ví dụ 2 — Không tự gắn vào mọi cửa sổ

Mục đích: Một cửa sổ thông thường không có dấu chính.

```rust
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
fn main() {
    let mut world = World::new();
    let created = world.spawn(Window::default());
    let entity = created.id();
    let primary = world.get::<PrimaryWindow>(entity);
    println!("{}", primary.is_some());
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
false
```

**Thử lỗi compiler:** Đổi `PrimaryWindow` trong `get` thành giá trị `true`: generic cần kiểu.

## Ví dụ 3 — Chọn cửa sổ chính

Mục đích: Lọc cửa sổ chính thay vì cửa sổ phụ.

```rust
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
fn show(window: Single<&Window, With<PrimaryWindow>>) {
    println!("{}", window.focused);
}
fn main() {
    let mut app = App::new();
    let mut primary = Window::default();
    primary.focused = true;
    let world = app.world_mut();
    world.spawn((primary, PrimaryWindow));
    world.spawn(Window::default());
    app.add_systems(Update, show);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
true
```

**Thử lỗi compiler:** Đổi `With<PrimaryWindow>` thành `With<Window::default()>`: bộ lọc cần kiểu.

## Kiểm tra và giới hạn

Các ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/Window|Window]]: chứa thông tin cửa sổ được đánh dấu chính.
- [[Knowledge/Bevy/With|With]]: lọc entity có dấu PrimaryWindow.
- [[Knowledge/Bevy/Single|Single]]: yêu cầu đúng một cửa sổ khớp bộ lọc.

## Tự kiểm tra

1. `PrimaryWindow` phục vụ bước nào trong logic của game?
2. Chọn một ví dụ, dự đoán điều xảy ra nếu đổi dữ liệu liên quan rồi chạy lại.
3. Phân biệt lỗi compiler với trường hợp chạy được nhưng hành vi không đúng mong muốn.
