---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Tuple

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Tuple nhóm số lượng cố định các phần tử, mỗi vị trí có thể có kiểu riêng. Truy cập theo `.0`, `.1`; `(42,)` là tuple một phần tử còn `(42)` chỉ là biểu thức trong ngoặc. Kiểu tuple gồm kiểu của từng phần tử.

## Điểm cần nhớ

Một tuple có số phần tử và type từng vị trí cố định. Truy cập `.0` bắt đầu từ không; một tuple một phần tử cần dấu phẩy để phân biệt với ngoặc nhóm expression.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Hai phần tử

```rust
fn main() {
    let pair: (&str, i32) = ("Co", 3);
    println!("{} {}", pair.0, pair.1);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co 3`.

**Thử lỗi:** thay `pair.1);` bằng `pair.2);`. Tuple hai phần tử không có field thứ ba.

## Ví dụ 2 — Tuple một phần tử

```rust
fn main() {
    let one = (42,);
    println!("{}", one.0);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `42`.

**Thử lỗi:** thay `let one = (42,);` bằng `let one = (42);`. Ngoặc đơn không có dấu phẩy là số, không có field .0.

## Ví dụ 3 — Tuple khác kiểu

```rust
fn main() {
    let pair: (bool, &str) = (true, "ready");
    println!("{} {}", pair.0, pair.1);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `true ready`.

**Thử lỗi:** thay `(true, "ready");` bằng `("ready", true);`. Thứ tự kiểu của tuple không khớp khai báo.

## Liên hệ

- [[Knowledge/Rust/Destructuring|Destructuring]]: giải thích dùng pattern để tách giá trị; giúp hiểu cách dùng trong Tuple. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Unit|Unit]]: giải thích type và giá trị `()`; giúp hiểu cách dùng trong Tuple. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. (42) và (42,) khác nhau thế nào?
2. Type của tuple có phụ thuộc thứ tự phần tử không?
