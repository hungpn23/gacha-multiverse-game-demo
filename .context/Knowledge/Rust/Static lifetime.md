---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Static lifetime

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`'static` là lifetime có thể bao phủ toàn bộ thời gian chạy chương trình; dữ liệu string literal thường có lifetime này. Một local binding chứa `&'static str` vẫn có scope thông thường. Không thể gán nhãn static để biến dữ liệu cục bộ thành sống vĩnh viễn.

## Điểm cần nhớ

Một string literal có thể được tham chiếu trong cả thời gian chạy; tên biến tham chiếu tới literal vẫn chỉ dùng được trong scope của nó. Không nhầm lifetime của reference với scope của binding.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Literal

```rust
fn main() {
    let label: &'static str = "ready";
    println!("{label}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `ready`.

**Thử lỗi:** thay `let label: &'static str = "ready";` bằng `let owner = String::from("ready"); let label: &'static str = &owner;`. Dữ liệu owner cục bộ không sống đủ cho reference static.

## Liên hệ

- [[Knowledge/Rust/Lifetime|Lifetime]]: giải thích khoảng hợp lệ của reference; giúp hiểu cách dùng trong Static lifetime. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/String literal|String literal]]: giải thích literal chuỗi và reference static; giúp hiểu cách dùng trong Static lifetime. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Reference|Reference]]: giải thích giá trị tham chiếu tới dữ liệu; giúp hiểu cách dùng trong Static lifetime. Có thể đọc khi gặp phần liên quan.
