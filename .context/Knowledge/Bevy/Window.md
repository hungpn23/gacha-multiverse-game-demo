---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Window

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`Window` là dữ liệu cửa sổ của Bevy. Game đọc `focused` để không xử lý nhìn quanh và điều khiển con trỏ khi cửa sổ không được chọn. `focused` chỉ mô tả trạng thái tập trung; nó không phải trạng thái khóa con trỏ. Ví dụ tự đặt giá trị để minh họa, không chứng minh hệ điều hành thực sự đổi focus.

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

## Ví dụ — Đang chọn game

Mục đích: Mô phỏng cửa sổ đang nhận thao tác.

```rust
use bevy::prelude::Window;
fn main() {
    let mut window = Window::default();
    window.focused = true;
    println!("{}", window.focused);
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
true
```

**Thử lỗi compiler:** Đổi `focused = true` thành `focused = 1`: focused là bool.

## Kiểm tra và giới hạn

Ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/CursorOptions|CursorOptions]]: chứa thiết lập hiển thị và khóa con trỏ, khác với trạng thái tập trung của Window.
- [[Knowledge/Bevy/PrimaryWindow|PrimaryWindow]]: đánh dấu cửa sổ chính mà game cần đọc.
