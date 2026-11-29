---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Parameter and argument

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Parameter là binding trong khai báo function; argument là expression được truyền tại lời gọi. Số lượng và type argument phải phù hợp chữ ký function. Parameter trong function thông thường cần type tường minh.

## Điểm cần nhớ

Tên và type trong chữ ký là parameter; expression tại nơi gọi là argument. Truyền giá trị có thể move, copy hoặc mượn tùy type và chữ ký, không theo một quy tắc duy nhất.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Một tham số

```rust
fn main() {
    fn show(name: &str) { println!("{name}"); }
    show("Co");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co`.

**Thử lỗi:** thay `show("Co");` bằng `show(3);`. Argument i32 không khớp &str.

## Ví dụ 2 — Hai tham số

```rust
fn main() {
    fn add(a: i32, b: i32) -> i32 { a + b }
    println!("{}", add(2, 3));
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5`.

**Thử lỗi:** thay `add(2, 3)` bằng `add(2)`. Thiếu argument thứ hai.

## Ví dụ 3 — Mượn argument

```rust
fn main() {
    fn size(value: &str) -> usize { value.len() }
    let text = String::from("Co");
    println!("{}", size(&text));
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `2`.

**Thử lỗi:** thay `size(&text)` bằng `size(text)`. Function cần &str; String không khớp nếu không mượn.

## Liên hệ

- [[Knowledge/Rust/Function|Function]]: giải thích tham số, lời gọi và kết quả hàm; giúp hiểu cách dùng trong Parameter and argument. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Borrowing|Borrowing]]: giải thích mượn dữ liệu thay vì chuyển ownership; giúp hiểu cách dùng trong Parameter and argument. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Type|Type]]: giải thích type và các thao tác hợp lệ; giúp hiểu cách dùng trong Parameter and argument. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Argument và parameter ở vị trí nào?
2. Vì sao ví dụ 3 truyền &text?
