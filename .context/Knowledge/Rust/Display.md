---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Display

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`Display` là trait biểu diễn giá trị dưới dạng văn bản hướng người đọc; placeholder `{}` yêu cầu Display. Không phải mọi type đều có Display; `{:?}` là một lựa chọn khác khi type có Debug.

## Điểm cần nhớ

Display thường do type lựa chọn cách trình bày phù hợp với người đọc. Compiler kiểm tra trait cho `{}`; dùng `{:?}` khi mục tiêu là quan sát Debug và type hỗ trợ.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — In số

```rust
fn main() {
    let value = 3;
    println!("{value}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `let value = 3;` bằng `let value = (3, 4);`. Tuple không triển khai Display cho placeholder mặc định.

## Liên hệ

- [[Knowledge/Rust/Trait|Trait]]: giải thích hợp đồng khả năng của type; giúp hiểu cách dùng trong Display. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Format string|Format string]]: giải thích placeholder trong định dạng; giúp hiểu cách dùng trong Display. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Impl|Impl]]: giải thích nơi định nghĩa associated item hoặc triển khai trait; giúp hiểu cách dùng trong Display. Có thể đọc khi gặp phần liên quan.
