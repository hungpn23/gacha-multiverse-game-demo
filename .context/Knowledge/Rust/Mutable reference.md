---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Mutable reference

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`&mut T` là reference cho phép truy cập độc quyền dữ liệu được mượn trong khoảng dùng của reference. Nó khác `let mut`, vốn điều khiển khả năng gán lại binding. Các lần mượn xung đột không được sử dụng chồng lấn.

## Điểm cần nhớ

Với `let view = &mut value`, bản thân tên `view` không cần `mut` chỉ để sửa dữ liệu qua reference. Muốn gán lại `view` sang reference khác thì binding `view` mới cần `mut`.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Sửa qua reference

```rust
fn main() {
    let mut score = 1;
    let view = &mut score;
    *view += 2;
    println!("{score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `let mut score = 1;` bằng `let score = 1;`. Không thể tạo mutable borrow từ binding bất biến.

## Ví dụ 2 — Hàm sửa dữ liệu

```rust
fn main() {
    fn add_one(value: &mut i32) {
        *value += 1;
    }
    let mut value = 4;
    add_one(&mut value);
    println!("{value}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5`.

**Thử lỗi:** thay `add_one(&mut value);` bằng `add_one(&value);`. Hàm cần &mut i32, shared reference không đủ.

## Ví dụ 3 — Mượn tuần tự

```rust
fn main() {
    let mut value = 1;
    let first = &mut value;
    *first += 1;
    let second = &mut value;
    *second += 1;
    println!("{value}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `*second += 1;` bằng `*second += 1; *first += 1;`. Dùng first sau khi second được tạo làm hai mutable borrow chồng lấn.

## Liên hệ

- [[Knowledge/Rust/Borrowing|Borrowing]]: giải thích mượn dữ liệu thay vì chuyển ownership; giúp hiểu cách dùng trong Mutable reference. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Mutability|Mutability]]: giải thích quyền sửa binding hoặc dữ liệu; giúp hiểu cách dùng trong Mutable reference. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Dereference|Dereference]]: giải thích truy cập giá trị qua reference; giúp hiểu cách dùng trong Mutable reference. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Vì sao binding view không cần mut để sửa số qua nó?
2. Điều gì thay đổi nếu dùng first sau second?
