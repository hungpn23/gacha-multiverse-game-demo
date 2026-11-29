---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Single

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`Single<D, F>` là tham số system lấy dữ liệu của đúng một entity khớp truy vấn và bộ lọc `F`. Game dùng nó với cửa sổ chính để đọc/đổi thiết lập chuột. Khi cần tách nhiều giá trị bên trong, `into_inner()` trả bộ dữ liệu đã chọn để có thể đọc cửa sổ và sửa thiết lập chuột như trong `src/cursor.rs`. Theo mã Bevy 0.20.1, nếu không có hoặc có nhiều hơn một entity khớp, xác thực thất bại và system bị bỏ qua theo quy tắc xử lý của Bevy; đây là hành vi lúc chạy, không phải lỗi compiler. Ví dụ tạo dữ liệu giả trong bộ nhớ.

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

## Ví dụ 1 — Đọc thiết lập chuột

Mục đích: Lấy thiết lập của đúng một cửa sổ chính.

```rust
use bevy::prelude::*;
use bevy::window::{CursorOptions, PrimaryWindow};
fn show(cursor: Single<&CursorOptions, With<PrimaryWindow>>) {
    println!("{}", cursor.visible);
}
fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn((CursorOptions::default(), PrimaryWindow));
    app.add_systems(Update, show);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
true
```

**Thử lỗi compiler:** Đổi `Single<&CursorOptions, ...>` thành `Single<CursorOptions, ...>`: dữ liệu truy vấn cần dạng tham chiếu phù hợp.

## Ví dụ 2 — Sửa thiết lập chuột

Mục đích: Cho phép sửa cấu hình của cửa sổ chính.

```rust
use bevy::prelude::*;
use bevy::window::{CursorOptions, PrimaryWindow};
fn hide(window: Single<(&Window, &mut CursorOptions), With<PrimaryWindow>>) {
    let (_window, mut cursor) = window.into_inner();
    cursor.visible = false;
    println!("{}", cursor.visible);
}
fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn((Window::default(), CursorOptions::default(), PrimaryWindow));
    app.add_systems(Update, hide);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
false
```

**Thử lỗi compiler:** Bỏ `mut` của cursor sau `into_inner()`: không thể sửa visible.

## Ví dụ 3 — Thiếu cửa sổ

Mục đích: Không có cửa sổ phù hợp nên dòng trong system không chạy.

```rust
use bevy::prelude::*;
use bevy::window::{CursorOptions, PrimaryWindow};
fn show(_cursor: Single<&CursorOptions, With<PrimaryWindow>>) {
    println!("đang chạy system");
}
fn main() {
    let mut app = App::new();
    app.add_systems(Update, show);
    println!("bắt đầu");
    app.update();
    println!("kết thúc");
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
bắt đầu
kết thúc
```

**Thử lỗi compiler:** Đổi CursorOptions thành tên kiểu không tồn tại thì compiler báo không tìm thấy kiểu.

## Kiểm tra và giới hạn

Các ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/Query|Query]]: cùng truy cập dữ liệu entity, nhưng Single yêu cầu đúng một kết quả.
- [[Knowledge/Bevy/With|With]]: giới hạn entity nào được tính là kết quả phù hợp.
- [[Knowledge/Bevy/PrimaryWindow|PrimaryWindow]]: đánh dấu cửa sổ chính trong bộ lọc của game.

## Tự kiểm tra

1. `Single` phục vụ bước nào trong logic của game?
2. Chọn một ví dụ, dự đoán điều xảy ra nếu đổi dữ liệu liên quan rồi chạy lại.
3. Phân biệt lỗi compiler với trường hợp chạy được nhưng hành vi không đúng mong muốn.
