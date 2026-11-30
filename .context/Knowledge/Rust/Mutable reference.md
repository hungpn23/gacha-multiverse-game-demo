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

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Sửa qua reference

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

## Liên hệ

- [[Knowledge/Rust/Borrowing|Borrowing]]: giải thích mượn dữ liệu thay vì chuyển ownership; giúp hiểu cách dùng trong Mutable reference. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Mutability|Mutability]]: giải thích quyền sửa binding hoặc dữ liệu; giúp hiểu cách dùng trong Mutable reference. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Dereference|Dereference]]: giải thích truy cập giá trị qua reference; giúp hiểu cách dùng trong Mutable reference. Có thể đọc khi gặp phần liên quan.
