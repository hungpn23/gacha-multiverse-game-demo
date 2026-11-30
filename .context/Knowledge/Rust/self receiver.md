---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# self receiver

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`self` viết thường là receiver đại diện cho instance trong method. `self` nhận giá trị, `&self` mượn đọc và `&mut self` mượn độc quyền để sửa. Nó khác `Self` viết hoa: `Self` là tên type đang triển khai.

## Điểm cần nhớ

`self` biểu thị instance trong method; nó không tự nói rằng instance mutable. Chữ ký `&mut self` yêu cầu quyền mượn sửa; `self` có thể nhận ownership.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Mượn đọc

```rust
fn main() {
    struct Score(i32);
    impl Score { fn value(&self) -> i32 { self.0 } }
    let score = Score(2);
    println!("{}", score.value());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `2`.

**Thử lỗi:** thay `self.0 }` bằng `self.1 }`. Score không có field 1.

## Liên hệ

- [[Knowledge/Rust/Method|Method]]: giải thích function có receiver; giúp hiểu cách dùng trong self receiver. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Self type|Self type]]: giải thích tên type hiện hành; giúp hiểu cách dùng trong self receiver. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Borrowing|Borrowing]]: giải thích mượn dữ liệu thay vì chuyển ownership; giúp hiểu cách dùng trong self receiver. Có thể đọc khi gặp phần liên quan.
