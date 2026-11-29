---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Module

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Module nhóm định nghĩa vào namespace. `mod` khai báo module; path dùng `::` để đi tới item. Quyền truy cập giữa module được kiểm soát bằng visibility: item bên trong module mặc định private với module cha.

## Điểm cần nhớ

Một module tạo không gian tên để nhóm item. Việc import chỉ thay đổi tên có thể viết trong scope; nó không bỏ qua kiểm tra quyền truy cập.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Module bên trong

```rust
fn main() {
    mod greeting {
        pub fn hello() { println!("hello"); }
    }
    greeting::hello();
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `hello`.

**Thử lỗi:** thay `pub fn hello()` bằng `fn hello()`. Hàm private không được gọi từ module cha.

## Ví dụ 2 — Hai namespace

```rust
fn main() {
    mod first { pub fn value() -> i32 { 1 } }
    mod second { pub fn value() -> i32 { 2 } }
    println!("{} {}", first::value(), second::value());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `1 2`.

**Thử lỗi:** thay `second::value()` bằng `second::missing()`. Module second không có item missing.

## Ví dụ 3 — Module lồng nhau

```rust
fn main() {
    mod outer {
        pub mod inner { pub fn value() -> i32 { 3 } }
    }
    println!("{}", outer::inner::value());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `pub mod inner` bằng `mod inner`. Module inner private nên module cha bên ngoài không truy cập được.

## Liên hệ

- [[Knowledge/Rust/Visibility|Visibility]]: giải thích ranh giới truy cập item; giúp hiểu cách dùng trong Module. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Path|Path]]: giải thích đường dẫn `::`; giúp hiểu cách dùng trong Module. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/use|use]]: giải thích đưa tên từ path vào scope; giúp hiểu cách dùng trong Module. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Module giúp tránh xung đột tên thế nào?
2. Tại sao item private không gọi được từ module cha?
