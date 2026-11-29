---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# String slice

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`str` là dữ liệu chuỗi UTF-8 có kích thước không biết tại thời điểm biên dịch; `&str` là reference tới một đoạn chuỗi, thường gọi là string slice. Nó mượn dữ liệu, không tự sở hữu chuỗi. String literal thường có kiểu `&'static str`, nhưng không phải mọi `&str` đều static.

## Điểm cần nhớ

Reference tới chuỗi mang địa chỉ và độ dài byte; nó không cấp phát bản sao chỉ vì tạo view. Khi slice bằng chỉ số, ranh giới phải nằm trên ranh giới UTF-8, nếu không thao tác có thể panic lúc chạy.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Literal

```rust
fn main() {
    let word: &str = "arena";
    println!("{word}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `arena`.

**Thử lỗi:** thay `let word: &str = "arena";` bằng `let word: &str = 5;`. Số không phải string slice.

## Ví dụ 2 — Mượn String

```rust
fn main() {
    let owner = String::from("arena");
    let view: &str = &owner;
    println!("{view}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `arena`.

**Thử lỗi:** thay `let view: &str = &owner;` bằng `let view: &str = owner;`. Không thể gán String trực tiếp vào &str; cần mượn.

## Ví dụ 3 — Slice một đoạn

```rust
fn main() {
    let word = "arena";
    let prefix = &word[0..2];
    println!("{prefix}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `ar`.

**Thử lỗi:** thay `let prefix = &word[0..2];` bằng `let prefix: i32 = &word[0..2];`. String slice không phải số. Nếu chọn ranh giới giữa byte UTF-8, lỗi có thể xảy ra lúc chạy, không nhất thiết do compiler bắt.

## Liên hệ

- [[Knowledge/Rust/String|String]]: giải thích chuỗi UTF-8 có ownership; giúp hiểu cách dùng trong String slice. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Borrowing|Borrowing]]: giải thích mượn dữ liệu thay vì chuyển ownership; giúp hiểu cách dùng trong String slice. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Lifetime|Lifetime]]: giải thích khoảng hợp lệ của reference; giúp hiểu cách dùng trong String slice. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. &str có sở hữu chuỗi không?
2. Tại sao ranh giới slice cần xét UTF-8?
