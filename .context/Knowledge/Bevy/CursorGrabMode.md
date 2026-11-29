---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# CursorGrabMode

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`CursorGrabMode` mô tả cách giữ con trỏ trong cửa sổ: `None` cho phép rời cửa sổ, `Locked` yêu cầu khóa tại một vị trí, `Confined` giới hạn trong vùng cửa sổ. Game dùng `Locked` khi chơi và `None` khi nhả. Hỗ trợ phụ thuộc hệ điều hành: tài liệu Bevy 0.20.1 nêu macOS không hỗ trợ Confined, X11 không hỗ trợ Locked; hành vi thực tế cần thử trên máy. Ví dụ chỉ kiểm tra giá trị cấu hình.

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

## Ví dụ 1 — Trạng thái đang chơi

Mục đích: Kiểm tra chế độ khóa.

```rust
use bevy::window::CursorGrabMode;
fn main() {
    let mode = CursorGrabMode::Locked;
    println!("{}", mode == CursorGrabMode::Locked);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
true
```

**Thử lỗi compiler:** Thay Locked bằng biến thể không tồn tại như LockedForever.

## Ví dụ 2 — Đã nhả chuột

Mục đích: Kiểm tra chế độ cho phép rời cửa sổ.

```rust
use bevy::window::CursorGrabMode;
fn main() {
    let mode = CursorGrabMode::None;
    println!("{}", mode == CursorGrabMode::None);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
true
```

**Thử lỗi compiler:** Thay `CursorGrabMode::None` bằng `false`: hai kiểu khác nhau.

## Ví dụ 3 — Không chỉ kiểm tra ẩn

Mục đích: Phân biệt ẩn con trỏ với chế độ khóa.

```rust
use bevy::window::{CursorGrabMode, CursorOptions};
fn main() {
    let mut cursor = CursorOptions::default();
    cursor.visible = false;
    println!("{} {}", cursor.visible, cursor.grab_mode == CursorGrabMode::Locked);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
false false
```

**Thử lỗi compiler:** Thay `cursor.visible = false` bằng `cursor.visible = 0`: visible là bool.

## Kiểm tra và giới hạn

Các ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/CursorOptions|CursorOptions]]: lưu chế độ giữ chuột trong trường grab_mode.
- [[Knowledge/Bevy/AccumulatedMouseMotion|AccumulatedMouseMotion]]: cung cấp chuyển động chuột để xoay góc nhìn khi game đã khóa chuột.

## Tự kiểm tra

1. `CursorGrabMode` phục vụ bước nào trong logic của game?
2. Chọn một ví dụ, dự đoán điều xảy ra nếu đổi dữ liệu liên quan rồi chạy lại.
3. Phân biệt lỗi compiler với trường hợp chạy được nhưng hành vi không đúng mong muốn.
