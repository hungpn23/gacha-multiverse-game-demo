---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Function pointer

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Tên function như `hello` có thể được truyền như một giá trị; `hello()` mới gọi hàm. Kiểu `fn()` biểu diễn function pointer không tham số, trả unit. Chữ ký của function truyền vào phải khớp type được yêu cầu.

## Điểm cần nhớ

Viết `hello` để truyền function; viết `hello()` để gọi và lấy kết quả. `fn()` là type của function pointer với chữ ký cụ thể, không đồng nghĩa mọi closure có môi trường capture đều là function pointer.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Truyền hàm

```rust
fn main() {
    fn hello() { println!("hello"); }
    fn run(action: fn()) { action(); }
    run(hello);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `hello`.

**Thử lỗi:** thay `run(hello);` bằng `run(hello());`. hello() gọi hàm và trả unit, không phải function pointer.

## Liên hệ

- [[Knowledge/Rust/Function|Function]]: giải thích tham số, lời gọi và kết quả hàm; giúp hiểu cách dùng trong Function pointer. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Type|Type]]: giải thích type và các thao tác hợp lệ; giúp hiểu cách dùng trong Function pointer. Có thể đọc khi gặp phần liên quan.
