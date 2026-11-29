---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Unit

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`()` là unit type và cũng là giá trị duy nhất của type đó. Function không ghi kiểu trả về thường trả `()`. Unit là giá trị cụ thể, gần với mục đích của void trong TypeScript nhưng không hoàn toàn giống.

## Điểm cần nhớ

Unit không có nghĩa là không có giá trị: `()` vừa là tên type vừa là giá trị duy nhất của nó. Khi kiểm tra function báo sai kiểu trả về, hãy xem expression cuối có vô tình kết thúc bằng `;` không.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Giá trị unit

```rust
fn main() {
    let result = ();
    println!("{result:?}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `()`.

**Thử lỗi:** thay `let result = ();` bằng `let result: () = 1;`. Số nguyên không phải giá trị unit.

## Ví dụ 2 — Function không trả dữ liệu

```rust
fn main() {
    fn greet() {
        println!("hello");
    }
    let result = greet();
    println!("{result:?}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `hello`, rồi `()`.

**Thử lỗi:** thay `let result = greet();` bằng `let result: i32 = greet();`. greet trả unit, không phải i32.

## Ví dụ 3 — Block có dấu chấm phẩy

```rust
fn main() {
    let result = {
        3;
    };
    println!("{result:?}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `()`.

**Thử lỗi:** thay `let result = {` bằng `let result: i32 = {`. Block kết thúc bằng statement nên trả unit, không phải i32.

## Liên hệ

- [[Knowledge/Rust/Function|Function]]: giải thích tham số, lời gọi và kết quả hàm; giúp hiểu cách dùng trong Unit. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Expression|Expression]]: giải thích biểu thức tạo giá trị; giúp hiểu cách dùng trong Unit. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Tại sao greet trả ()?
2. Chấm phẩy thay đổi giá trị cuối block như thế nào?
