---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Reference

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Reference là giá trị tham chiếu đến dữ liệu hợp lệ. `&T` cho quyền truy cập chia sẻ; `&mut T` cho quyền truy cập độc quyền theo quy tắc borrowing. Reference không chuyển ownership của dữ liệu nó trỏ tới.

## Điểm cần nhớ

Reference phải hợp lệ trong mọi lần sử dụng; lifetime biểu diễn yêu cầu đó. Shared reference thường cho phép nhiều lượt đọc; mutable reference là quyền truy cập độc quyền trong phạm vi mượn.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Reference đọc

```rust
fn main() {
    let score = 3;
    let view: &i32 = &score;
    println!("{}", *view);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `let view: &i32 = &score;` bằng `let view: &i32 = score;`. Giá trị i32 không phải reference &i32.

## Liên hệ

- [[Knowledge/Rust/Borrowing|Borrowing]]: giải thích mượn dữ liệu thay vì chuyển ownership; giúp hiểu cách dùng trong Reference. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Mutable reference|Mutable reference]]: giải thích quyền truy cập độc quyền qua `&mut`; giúp hiểu cách dùng trong Reference. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Lifetime|Lifetime]]: giải thích khoảng hợp lệ của reference; giúp hiểu cách dùng trong Reference. Có thể đọc khi gặp phần liên quan.
