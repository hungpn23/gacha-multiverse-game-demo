---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# String

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`String` là chuỗi UTF-8 sở hữu bộ nhớ và có thể thay đổi khi được phép. Nó khác string slice mượn `&str`: `String` quản lý dữ liệu của mình. `len()` đếm byte, không đếm ký tự hiển thị.

## Điểm cần nhớ

Phân biệt quyền sở hữu với khả năng sửa: một String có thể là bất biến nếu binding không `mut`. `&str` là góc nhìn mượn; một function chỉ đọc thường có thể nhận `&str`.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Tạo chuỗi

```rust
fn main() {
    let name = String::from("Co");
    println!("{name}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co`.

**Thử lỗi:** thay `let name = String::from("Co");` bằng `let name: i32 = String::from("Co");`. String không phải i32.

## Ví dụ 2 — Nối thêm

```rust
fn main() {
    let mut name = String::from("Co");
    name.push_str(" game");
    println!("{name}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co game`.

**Thử lỗi:** thay `let mut name = String::from("Co");` bằng `let name = String::from("Co");`. push_str cần sửa String nên binding cần mut.

## Ví dụ 3 — Đếm byte

```rust
fn main() {
    let name = String::from("Cò");
    println!("{}", name.len());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `name.len()` bằng `name.missing_method()`. String không có method missing_method; byte và ký tự là hai khái niệm khác nhau.

## Liên hệ

- [[Knowledge/Rust/String slice|String slice]]: giải thích góc nhìn mượn `&str`; giúp hiểu cách dùng trong String. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Ownership|Ownership]]: giải thích trách nhiệm quản lý giá trị; giúp hiểu cách dùng trong String. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/UTF-8|UTF-8]]: giải thích cách chuỗi biểu diễn bằng byte; giúp hiểu cách dùng trong String. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Tại sao String có thể cần mut?
2. Vì sao len của Cò là 3 dù có hai ký tự?
