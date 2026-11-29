---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# CursorOptions

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`CursorOptions` là dữ liệu cấu hình con trỏ của cửa sổ. Trong `src/cursor.rs`, game đổi `visible` và `grab_mode` để ẩn/khóa khi chơi hoặc hiện/nhả khi bấm Esc. Hai trường là hai quyết định riêng: chỉ ẩn chưa chắc đã giữ con trỏ trong cửa sổ. Những ví dụ dưới chỉ thay đổi dữ liệu mô phỏng, không tạo cửa sổ hay thao tác chuột thật.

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

## Ví dụ 1 — Ẩn khi chơi

Mục đích: Mô phỏng bước ẩn con trỏ.

```rust
use bevy::window::CursorOptions;
fn main() {
    let mut cursor = CursorOptions::default();
    cursor.visible = false;
    println!("{}", cursor.visible);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
false
```

**Thử lỗi compiler:** Đổi `visible = false` thành `visible = 1`: trường cần bool.

## Ví dụ 2 — Khóa và ẩn

Mục đích: Mô phỏng hai thiết lập khi bắt đầu chơi.

```rust
use bevy::window::{CursorGrabMode, CursorOptions};
fn main() {
    let mut cursor = CursorOptions::default();
    cursor.visible = false;
    cursor.grab_mode = CursorGrabMode::Locked;
    println!("{} {}", cursor.visible, cursor.grab_mode == CursorGrabMode::Locked);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
false true
```

**Thử lỗi compiler:** Đổi `CursorGrabMode::Locked` thành `true`: grab_mode cần CursorGrabMode.

## Ví dụ 3 — Nhả khi bấm Esc

Mục đích: Mô phỏng trạng thái sau thao tác Esc.

```rust
use bevy::window::{CursorGrabMode, CursorOptions};
fn main() {
    let mut cursor = CursorOptions::default();
    cursor.visible = true;
    cursor.grab_mode = CursorGrabMode::None;
    println!("{} {}", cursor.visible, cursor.grab_mode == CursorGrabMode::None);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
true true
```

**Thử lỗi compiler:** Bỏ `mut` khỏi cursor: không thể sửa các trường.

## Kiểm tra và giới hạn

Các ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/CursorGrabMode|CursorGrabMode]]: quy định chế độ giữ chuột được lưu trong grab_mode.
- [[Knowledge/Bevy/Single|Single]]: giúp system lấy cấu hình của đúng một cửa sổ.

## Tự kiểm tra

1. `CursorOptions` phục vụ bước nào trong logic của game?
2. Chọn một ví dụ, dự đoán điều xảy ra nếu đổi dữ liệu liên quan rồi chạy lại.
3. Phân biệt lỗi compiler với trường hợp chạy được nhưng hành vi không đúng mong muốn.
