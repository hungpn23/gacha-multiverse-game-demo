---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# MouseButton

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`MouseButton` biểu diễn nút chuột như `Left`, `Right`, `Middle`. Game kết hợp `ButtonInput<MouseButton>` với `just_pressed` để nhận lần nhấp trái khóa chuột trở lại. Ví dụ tự mô phỏng trạng thái nút và không nhận chuột thật.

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

## Ví dụ 1 — Nhấp trái

Mục đích: Mô phỏng lần nhấp trái để quay lại chơi.

```rust
use bevy::prelude::{ButtonInput, MouseButton};
fn main() {
    let mut buttons = ButtonInput::<MouseButton>::default();
    buttons.press(MouseButton::Left);
    println!("{}", buttons.just_pressed(MouseButton::Left));
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
true
```

**Thử lỗi compiler:** Đổi MouseButton::Left thành KeyCode::KeyW: bộ nút cần MouseButton.

## Ví dụ 2 — Chuột phải không phải chuột trái

Mục đích: Kiểm tra nút đang nhấn.

```rust
use bevy::prelude::{ButtonInput, MouseButton};
fn main() {
    let mut buttons = ButtonInput::<MouseButton>::default();
    buttons.press(MouseButton::Right);
    println!("{} {}", buttons.pressed(MouseButton::Left), buttons.pressed(MouseButton::Right));
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
false true
```

**Thử lỗi compiler:** Bỏ `mut` ở buttons: không thể mô phỏng nhấn.

## Ví dụ 3 — Nhả nút

Mục đích: Trạng thái giữ nút trái kết thúc sau khi nhả.

```rust
use bevy::prelude::{ButtonInput, MouseButton};
fn main() {
    let mut buttons = ButtonInput::<MouseButton>::default();
    buttons.press(MouseButton::Left);
    buttons.release(MouseButton::Left);
    println!("{}", buttons.pressed(MouseButton::Left));
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
false
```

**Thử lỗi compiler:** Thay MouseButton::Left bằng chuỗi: release cần nút chuột.

## Kiểm tra và giới hạn

Các ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/ButtonInput|ButtonInput]]: theo dõi trạng thái của các nút MouseButton.
- [[Knowledge/Bevy/CursorOptions|CursorOptions]]: được game thay đổi khi nhận lần nhấp trái.

## Tự kiểm tra

1. `MouseButton` phục vụ bước nào trong logic của game?
2. Chọn một ví dụ, dự đoán điều xảy ra nếu đổi dữ liệu liên quan rồi chạy lại.
3. Phân biệt lỗi compiler với trường hợp chạy được nhưng hành vi không đúng mong muốn.
