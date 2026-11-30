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

`With<T>` là bộ lọc chọn entity có component `T`, thường đi cùng `Query` hoặc `Single`. Ví dụ, `With<PrimaryWindow>` lọc cửa sổ chính trước khi đọc hay sửa dữ liệu chuột. Nó lọc sự hiện diện, không cung cấp trực tiếp giá trị của `T`. Ví dụ tạo dữ liệu giả, không mở cửa sổ.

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

Ví dụ bên dưới là chương trình độc lập: chép toàn bộ code vào `tmp/game-knowledge/src/main.rs`, rồi chạy lệnh ghi dưới ví dụ. Cần dependency đã tải hoặc kết nối mạng. Ví dụ mô phỏng phần logic liên quan, không mở cửa sổ đồ họa.

## Ví dụ — Chọn đúng cửa sổ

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

## Kiểm tra và giới hạn

Ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/Query|Query]]: có thể kết hợp với With để chỉ lấy entity có component nhất định.
- [[Knowledge/Bevy/Single|Single]]: có thể dùng With để chọn đúng một cửa sổ chính.
- [[Knowledge/Bevy/PrimaryWindow|PrimaryWindow]]: là dấu mà With dùng để chọn cửa sổ chính.
