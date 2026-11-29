---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Borrowing

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Borrowing là mượn quyền truy cập dữ liệu mà không chuyển ownership. `&T` là shared reference; nhiều lượt mượn đọc có thể cùng tồn tại nếu không có quyền sửa xung đột. Compiler kiểm tra dữ liệu được mượn còn hợp lệ và xét lần dùng thực tế của reference.

## Điểm cần nhớ

Lần dùng cuối của một reference có thể kết thúc trước cuối block. Tại thời điểm có mutable borrow đang còn được dùng, các lượt truy cập xung đột tới cùng dữ liệu bị từ chối; đây là mô hình nền cho dữ liệu thông thường.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Mượn để đọc

```rust
fn main() {
    let name = String::from("Co");
    let view = &name;
    println!("{view}");
    println!("{name}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co`, rồi `Co`.

**Thử lỗi:** thay `let view = &name;` bằng `let view = name;`. Gán trực tiếp chuyển String, vì vậy name không còn dùng được.

## Ví dụ 2 — Hàm mượn

```rust
fn main() {
    fn show(name: &str) {
        println!("{name}");
    }
    let name = String::from("Co");
    show(&name);
    println!("{name}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co`, rồi `Co`.

**Thử lỗi:** thay `show(&name);` bằng `show(name);`. Hàm cần reference &str, không nhận String trực tiếp ở vị trí này.

## Ví dụ 3 — Nhiều lượt đọc

```rust
fn main() {
    let name = String::from("arena");
    let first = &name;
    let second = &name;
    println!("{first} {second}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `arena arena`.

**Thử lỗi:** thay `let second = &name;` bằng `let second: i32 = &name;`. Reference tới String không phải i32.

## Liên hệ

- [[Knowledge/Rust/Ownership|Ownership]]: giải thích trách nhiệm quản lý giá trị; giúp hiểu cách dùng trong Borrowing. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Mutable reference|Mutable reference]]: giải thích quyền truy cập độc quyền qua `&mut`; giúp hiểu cách dùng trong Borrowing. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Lifetime|Lifetime]]: giải thích khoảng hợp lệ của reference; giúp hiểu cách dùng trong Borrowing. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Vì sao dùng lại name sau show được?
2. Khi nào shared borrow xung đột với mutable borrow?
