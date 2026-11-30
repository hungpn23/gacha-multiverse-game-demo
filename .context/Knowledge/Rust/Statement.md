---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Statement

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Statement thực hiện một hành động trong block, ví dụ khai báo `let` hoặc expression có dấu `;`. Expression statement thường bỏ giá trị trả về; expression cuối block không có `;` có thể là giá trị của block.

## Điểm cần nhớ

`let x = 3;` là statement; `3 + 4` là expression. Phần tử cuối của block nếu có `;` là statement và không trả giá trị expression đó ra ngoài.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Khai báo

```rust
fn main() {
    let score = 3;
    println!("{score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `let score = 3;` bằng `let score = ;`. Statement let cần biểu thức hợp lệ sau dấu bằng.

## Liên hệ

- [[Knowledge/Rust/Expression|Expression]]: giải thích biểu thức tạo giá trị; giúp hiểu cách dùng trong Statement. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Binding|Binding]]: giải thích tên gắn với giá trị và cách khai báo; giúp hiểu cách dùng trong Statement. Có thể đọc khi gặp phần liên quan.
