---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Function

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Function được khai báo bằng `fn`, nhận parameter có kiểu và có thể trả giá trị. Argument là giá trị tại lời gọi. `main` là điểm bắt đầu của executable; biểu thức cuối block không có dấu chấm phẩy có thể là giá trị trả về.

## Điểm cần nhớ

Dòng `fn add(a: i32, b: i32) -> i32` nói rõ tên, hai đầu vào và type kết quả. `return` là lựa chọn cho trả sớm; expression ở cuối không có `;` cũng có thể trả giá trị.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Tham số

```rust
fn main() {
    fn greet(name: &str) {
        println!("Hello {name}");
    }
    greet("Co");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Hello Co`.

**Thử lỗi:** thay `greet("Co");` bằng `greet(12);`. Argument số không khớp tham số &str.

## Liên hệ

- [[Knowledge/Rust/Expression|Expression]]: giải thích biểu thức tạo giá trị; giúp hiểu cách dùng trong Function. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Unit|Unit]]: giải thích type và giá trị `()`; giúp hiểu cách dùng trong Function. Có thể đọc khi gặp phần liên quan.
