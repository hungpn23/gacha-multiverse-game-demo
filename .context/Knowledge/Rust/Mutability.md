---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Mutability

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`mut` trên binding cho phép gán lại binding hoặc thay đổi dữ liệu do binding quản lý nếu các quy tắc truy cập khác cho phép. Binding mặc định bất biến. `let mut` không đồng nghĩa một mutable reference và không bỏ qua quy tắc mượn.

## Điểm cần nhớ

`mut` áp dụng cho binding trong khai báo. Một binding có thể được che bằng `let` mới mà không cần `mut`; khi mượn sửa dữ liệu còn phải tuân theo quy tắc reference.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Gán lại

```rust
fn main() {
    let mut score = 1;
    score += 1;
    println!("{score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `2`.

**Thử lỗi:** thay `let mut score = 1;` bằng `let score = 1;`. Không thể gán lại binding bất biến.

## Ví dụ 2 — Sửa dữ liệu

```rust
fn main() {
    let mut name = String::from("Co");
    name.push_str(" game");
    println!("{name}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co game`.

**Thử lỗi:** thay `let mut name = String::from("Co");` bằng `let name = String::from("Co");`. push_str cần quyền sửa String.

## Ví dụ 3 — Binding reference

```rust
fn main() {
    let mut a = 1;
    let mut b = 2;
    let mut view = &mut a;
    *view += 1;
    view = &mut b;
    *view += 1;
    println!("{a} {b}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `2 3`.

**Thử lỗi:** thay `let mut view = &mut a;` bằng `let view = &mut a;`. Muốn gán reference sang binding khác thì chính binding view phải mut.

## Liên hệ

- [[Knowledge/Rust/Binding|Binding]]: giải thích tên gắn với giá trị và cách khai báo; giúp hiểu cách dùng trong Mutability. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Mutable reference|Mutable reference]]: giải thích quyền truy cập độc quyền qua `&mut`; giúp hiểu cách dùng trong Mutability. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Phân biệt let mut x với &mut x.
2. Vì sao có thể sửa qua một &mut dù tên reference không mut?
