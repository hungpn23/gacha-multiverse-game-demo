---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Lifetime

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Lifetime mô tả phạm vi mà reference phải hợp lệ. Compiler thường suy luận lifetime; khi chữ ký hàm trả reference và quan hệ chưa rõ, annotation như `'a` diễn đạt quan hệ giữa input và output. Annotation không kéo dài dữ liệu và `'static` không có nghĩa biến chứa reference sống mãi.

## Điểm cần nhớ

Annotation nói về quan hệ hợp lệ của reference, không ra lệnh giữ dữ liệu sống lâu hơn. Với một input reference duy nhất, compiler thường có thể suy ra quan hệ output mà không cần ghi annotation.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Mượn trong phạm vi

```rust
fn main() {
    let owner = String::from("arena");
    let view = &owner;
    println!("{view}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `arena`.

**Thử lỗi:** thêm `drop(owner);` trước `println!`. Compiler báo không thể chuyển owner khi view còn được dùng.

## Liên hệ

- [[Knowledge/Rust/Borrowing|Borrowing]]: giải thích mượn dữ liệu thay vì chuyển ownership; giúp hiểu cách dùng trong Lifetime. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/String slice|String slice]]: giải thích góc nhìn mượn `&str`; giúp hiểu cách dùng trong Lifetime. Có thể đọc khi gặp phần liên quan.
