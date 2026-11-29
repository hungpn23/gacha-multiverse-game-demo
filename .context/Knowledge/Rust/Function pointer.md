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

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Truyền hàm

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

## Ví dụ 2 — Gọi hai lần

```rust
fn main() {
    fn hello() { println!("hi"); }
    fn twice(action: fn()) { action(); action(); }
    twice(hello);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `hi`, rồi `hi`.

**Thử lỗi:** thay `fn hello()` bằng `fn hello(_x: i32)`. Function cần tham số không khớp fn().

## Ví dụ 3 — Function có tham số

```rust
fn main() {
    fn double(value: i32) -> i32 { value * 2 }
    let action: fn(i32) -> i32 = double;
    println!("{}", action(3));
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `6`.

**Thử lỗi:** thay `fn(i32) -> i32 = double` bằng `fn(bool) -> i32 = double`. Chữ ký function pointer không khớp hàm double.

## Liên hệ

- [[Knowledge/Rust/Function|Function]]: giải thích tham số, lời gọi và kết quả hàm; giúp hiểu cách dùng trong Function pointer. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Type|Type]]: giải thích type và các thao tác hợp lệ; giúp hiểu cách dùng trong Function pointer. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Truyền hello và hello() khác nhau thế nào?
2. Vì sao function nhận tham số không khớp fn()?
