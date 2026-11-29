---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Path

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Path xác định đường dẫn đến item trong namespace; `::` ngăn cách thành phần. `module::item`, `Type::associated_function` và `Enum::Variant` dùng cùng dấu phân tách nhưng trỏ tới các loại item khác nhau.

## Điểm cần nhớ

Dấu `::` không chỉ dành cho module: nó còn xuất hiện khi gọi associated function và chọn enum variant. Cần nhìn phần bên trái để biết đường dẫn đang chỉ tới loại item nào.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Tới module

```rust
fn main() {
    mod game { pub fn score() -> i32 { 5 } }
    println!("{}", game::score());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5`.

**Thử lỗi:** thay `game::score()` bằng `game::missing()`. Module không chứa function missing.

## Ví dụ 2 — Tới type

```rust
fn main() {
    let name = String::from("Co");
    println!("{name}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co`.

**Thử lỗi:** thay `String::from("Co")` bằng `String::missing("Co")`. String không có associated function missing.

## Ví dụ 3 — Tới variant

```rust
fn main() {
    enum State { Ready }
    let _state = State::Ready;
    println!("ready");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `ready`.

**Thử lỗi:** thay `State::Ready;` bằng `State::Missing;`. Enum không có variant Missing.

## Liên hệ

- [[Knowledge/Rust/Module|Module]]: giải thích namespace và tổ chức item; giúp hiểu cách dùng trong Path. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Enum|Enum]]: giải thích type gồm các variant; giúp hiểu cách dùng trong Path. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Associated function|Associated function]]: giải thích function gắn với type; giúp hiểu cách dùng trong Path. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Dấu :: phân tách điều gì?
2. Type::function khác value.method như thế nào?
