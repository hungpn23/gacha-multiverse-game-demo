---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Copy

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`Copy` là trait đánh dấu kiểu có thể sao chép giá trị ngầm khi gán hoặc truyền. Kiểu như `i32` là Copy; `String` không phải Copy vì quản lý bộ nhớ được cấp phát. Một type không được đồng thời có xử lý hủy tài nguyên riêng qua Drop và Copy.

## Điểm cần nhớ

Copy không có nghĩa mọi type nhỏ đều mặc nhiên được phép sao chép: type phải triển khai trait phù hợp. Truyền một giá trị Copy vào function để lại giá trị cũ dùng được.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Sao chép số

```rust
fn main() {
    let first: i32 = 5;
    let second = first;
    println!("{first} {second}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5 5`.

**Thử lỗi:** thay `let first: i32 = 5;` bằng `let first = String::from("5");`. String không Copy nên first bị chuyển sang second và không thể dùng tiếp.

## Ví dụ 2 — Sao chép qua hàm

```rust
fn main() {
    fn print_number(number: i32) {
        println!("{number}");
    }
    let count = 3;
    print_number(count);
    println!("{count}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`, rồi `3`.

**Thử lỗi:** thay `fn print_number(number: i32)` bằng `fn print_number(number: String)`. Argument i32 không khớp String.

## Ví dụ 3 — Không phải Copy

```rust
fn main() {
    let first = String::from("a");
    let second = first.clone();
    println!("{first} {second}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `a a`.

**Thử lỗi:** thay `let second = first.clone();` bằng `let second = first;`. String không Copy; first đã move nên không thể in sau đó.

## Liên hệ

- [[Knowledge/Rust/Move|Move]]: giải thích chuyển ownership; giúp hiểu cách dùng trong Copy. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Clone|Clone]]: giải thích tạo bản sao tường minh; giúp hiểu cách dùng trong Copy. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Trait|Trait]]: giải thích hợp đồng khả năng của type; giúp hiểu cách dùng trong Copy. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. String và i32 khác nhau khi gán như thế nào?
2. Tại sao clone được dùng trong ví dụ 3?
