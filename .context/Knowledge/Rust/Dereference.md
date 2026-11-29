---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Dereference

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`*reference` truy cập giá trị mà reference trỏ tới; trong ngữ cảnh `use`, `*` lại có nghĩa glob import. Rust có thể tự dereference trong một số tình huống như gọi method hoặc truy cập field, nên không phải lúc nào cũng viết `*`.

## Điểm cần nhớ

Khi `view` có type `&i32`, `*view` là cách truy cập số được tham chiếu. Auto-deref có thể giúp truy cập field hoặc gọi method mà không cần viết dấu sao.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Đọc qua reference

```rust
fn main() {
    let number = 3;
    let view = &number;
    println!("{}", *view);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `let view = &number;` bằng `let view: &i32 = number;`. Cần reference &i32, không phải i32.

## Ví dụ 2 — Sửa qua mutable reference

```rust
fn main() {
    let mut number = 3;
    let view = &mut number;
    *view += 2;
    println!("{number}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5`.

**Thử lỗi:** thay `let view = &mut number;` bằng `let view = &number;`. Shared reference không cho phép sửa số qua nó.

## Ví dụ 3 — Tự dereference field

```rust
fn main() {
    struct Score(i32);
    let score = Score(3);
    let view = &score;
    println!("{}", view.0);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `view.0` bằng `view.1`. Score không có field 1; tự dereference không tạo field mới.

## Liên hệ

- [[Knowledge/Rust/Borrowing|Borrowing]]: giải thích mượn dữ liệu thay vì chuyển ownership; giúp hiểu cách dùng trong Dereference. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Mutable reference|Mutable reference]]: giải thích quyền truy cập độc quyền qua `&mut`; giúp hiểu cách dùng trong Dereference. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/use|use]]: giải thích đưa tên từ path vào scope; giúp hiểu cách dùng trong Dereference. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Dấu * ở use khác ở *view thế nào?
2. Shared reference có cho phép sửa số thông thường không?
