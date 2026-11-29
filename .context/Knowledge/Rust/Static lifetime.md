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

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Literal

```rust
fn main() {
    let label: &'static str = "ready";
    println!("{label}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `ready`.

**Thử lỗi:** thay `let label: &'static str = "ready";` bằng `let owner = String::from("ready"); let label: &'static str = &owner;`. Dữ liệu owner cục bộ không sống đủ cho reference static.

## Ví dụ 2 — Trả literal

```rust
fn main() {
    fn label() -> &'static str { "ready" }
    println!("{}", label());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `ready`.

**Thử lỗi:** thay `fn label() -> &'static str { "ready" }` bằng `fn label() -> &'static str { &String::from("ready") }`. Không thể trả reference static tới String tạm thời bị hủy.

## Ví dụ 3 — Scope binding

```rust
fn main() {
    {
        let label: &'static str = "ready";
        println!("{label}");
    }
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `ready`.

**Thử lỗi:** chuyển `println!("{label}");` xuống sau dấu `}` của block. Compiler báo label ngoài scope; static không kéo dài scope của binding.

## Liên hệ

- [[Knowledge/Rust/Lifetime|Lifetime]]: giải thích khoảng hợp lệ của reference; giúp hiểu cách dùng trong Static lifetime. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/String literal|String literal]]: giải thích literal chuỗi và reference static; giúp hiểu cách dùng trong Static lifetime. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Reference|Reference]]: giải thích giá trị tham chiếu tới dữ liệu; giúp hiểu cách dùng trong Static lifetime. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Dữ liệu static và local binding chứa reference khác nhau ra sao?
2. Annotation static có kéo dài String cục bộ không?
