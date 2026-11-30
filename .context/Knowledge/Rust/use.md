---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# use

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`use` đưa một tên từ path vào scope để có thể gọi ngắn hơn; nó không tạo bản sao item và không tự làm item private thành public. `use x::{A, B}` gom path có tiền tố chung; `*` là glob import khi dùng trong path.

## Điểm cần nhớ

`use` không giống copy/paste định nghĩa: item vẫn ở module gốc. `as` đặt tên cục bộ khác; glob import cần cân nhắc vì có thể làm khó nhận ra nguồn gốc tên.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Import function

```rust
fn main() {
    mod greetings { pub fn hello() { println!("hello"); } }
    use greetings::hello;
    hello();
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `hello`.

**Thử lỗi:** thay `use greetings::hello;` bằng `use greetings::missing;`. Module không có item missing.

## Liên hệ

- [[Knowledge/Rust/Module|Module]]: giải thích namespace và tổ chức item; giúp hiểu cách dùng trong use. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Path|Path]]: giải thích đường dẫn `::`; giúp hiểu cách dùng trong use. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Visibility|Visibility]]: giải thích ranh giới truy cập item; giúp hiểu cách dùng trong use. Có thể đọc khi gặp phần liên quan.
