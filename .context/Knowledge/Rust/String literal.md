---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# String literal

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

String literal là văn bản đặt giữa dấu ngoặc kép trong source. Literal thông thường có type `&'static str` và chứa dữ liệu UTF-8; một biến chứa reference này vẫn có scope bình thường. Khi cần dữ liệu sở hữu và có thể nối thêm, có thể tạo String từ literal.

## Điểm cần nhớ

Một literal thông thường trỏ tới dữ liệu có thời gian sống static; local binding giữ reference vẫn ra khỏi scope bình thường. Khi tạo String, chương trình tạo giá trị sở hữu riêng.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Literal

```rust
fn main() {
    let text: &str = "arena";
    println!("{text}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `arena`.

**Thử lỗi:** thay `let text: &str = "arena";` bằng `let text: i32 = "arena";`. Literal không phải i32.

## Liên hệ

- [[Knowledge/Rust/String slice|String slice]]: giải thích góc nhìn mượn `&str`; giúp hiểu cách dùng trong String literal. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/String|String]]: giải thích chuỗi UTF-8 có ownership; giúp hiểu cách dùng trong String literal. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Lifetime|Lifetime]]: giải thích khoảng hợp lệ của reference; giúp hiểu cách dùng trong String literal. Có thể đọc khi gặp phần liên quan.
