---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Type

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Type quy định tập giá trị và các thao tác hợp lệ. `i32` là số nguyên có dấu 32 bit; type annotation có dạng `name: Type`. Compiler suy luận nhiều type, nhưng không tự chuyển chuỗi sang số hay bỏ kiểm tra type.

## Điểm cần nhớ

Type của expression được kiểm tra trước khi chương trình chạy. Một giá trị có type này không tự trở thành type khác chỉ vì biểu diễn nhìn giống nhau; ví dụ chuỗi `"3"` không phải số `3`.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Số nguyên

```rust
fn main() {
    let score: i32 = -3;
    println!("{score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `-3`.

**Thử lỗi:** thay `let score: i32 = -3;` bằng `let score: i32 = "-3";`. Literal chuỗi có kiểu khác i32.

## Ví dụ 2 — Suy luận kiểu

```rust
fn main() {
    let count = 5;
    let next = count + 1;
    println!("{next}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `6`.

**Thử lỗi:** thay `let next = count + 1;` bằng `let next = count + "1";`. Phép cộng số với chuỗi không được định nghĩa.

## Ví dụ 3 — Giới hạn số nguyên

```rust
fn main() {
    let value: u8 = 255;
    println!("{value}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `255`.

**Thử lỗi:** thay `let value: u8 = 255;` bằng `let value: u8 = 256;`. 256 nằm ngoài miền của u8 nên literal bị từ chối.

## Liên hệ

- [[Knowledge/Rust/Binding|Binding]]: giải thích tên gắn với giá trị và cách khai báo; giúp hiểu cách dùng trong Type. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Suy luận kiểu có nghĩa là bỏ kiểm tra kiểu không?
2. Miền giá trị i32 và u8 khác nhau thế nào?
