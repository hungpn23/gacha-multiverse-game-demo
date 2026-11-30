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

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Tới module

```rust
fn main() {
    mod game { pub fn score() -> i32 { 5 } }
    println!("{}", game::score());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5`.

**Thử lỗi:** thay `game::score()` bằng `game::missing()`. Module không chứa function missing.

## Liên hệ

- [[Knowledge/Rust/Module|Module]]: giải thích namespace và tổ chức item; giúp hiểu cách dùng trong Path. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Enum|Enum]]: giải thích type gồm các variant; giúp hiểu cách dùng trong Path. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Associated function|Associated function]]: giải thích function gắn với type; giúp hiểu cách dùng trong Path. Có thể đọc khi gặp phần liên quan.
