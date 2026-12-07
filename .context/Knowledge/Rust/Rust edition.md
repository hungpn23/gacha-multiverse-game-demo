---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Rust edition

**Mức độ nắm:** Chưa đánh giá.

## Định nghĩa

Edition là bộ quy tắc ngôn ngữ được chọn cho mã Rust của một package. Ví dụ một edition có thể dành riêng một từ khóa mới. `edition = "2024"` yêu cầu Cargo biên dịch mã của game theo quy tắc edition 2024. Số phiên bản của compiler `rustc` được quản lý riêng. Một compiler hỗ trợ nhiều edition, và thư viện của game có thể dùng edition khác game. [Rust Edition Guide](https://doc.rust-lang.org/edition-guide/editions/index.html)

## Ví dụ chạy riêng

Cần `rustc` hỗ trợ cả edition 2021 và 2024. Từ root repo, chạy `mkdir -p tmp`, rồi chép chương trình in số hàng vào `tmp/rust-edition-demo.rs`.

```rust
fn main() {
    let gen = 12;

    println!("Hàng {gen}");
}
```

Từ root, chạy `rustc --edition 2021 tmp/rust-edition-demo.rs -o tmp/rust-edition-demo && ./tmp/rust-edition-demo`. Kết quả dự kiến là `Hàng 12`.

## Thử lỗi

Chạy `rustc --edition 2024 tmp/rust-edition-demo.rs -o tmp/rust-edition-demo`. Compiler báo `expected identifier, found reserved keyword 'gen'` vì `gen` là từ khóa dành riêng trong edition 2024. Đổi cả hai chỗ `gen` thành `row` để ví dụ chạy lại dưới edition 2024. [Từ khóa `gen` trong Rust 2024](https://doc.rust-lang.org/edition-guide/rust-2024/gen-keyword.html)

## Liên hệ

- [[Knowledge/Rust/Cargo.toml|Cargo.toml]] giải thích nơi đặt trường `edition` khi dùng Cargo.
- [[Maps/Rust learning map#Cách chạy ví dụ|Cách chạy ví dụ]] có mẫu dùng `rustc --edition 2024` cho chương trình độc lập.
