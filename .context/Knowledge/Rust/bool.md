---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# bool

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`bool` là type boolean với hai giá trị `true` và `false`. Các phép so sánh như `==` tạo bool; điều kiện `if` yêu cầu bool. Rust không áp dụng truthy/falsy cho số hoặc chuỗi như JavaScript.

## Điểm cần nhớ

Toán tử so sánh tạo bool, có thể lưu vào binding hoặc dùng làm điều kiện. Đừng nhầm chữ `"false"` là chuỗi với literal `false` là bool.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Giá trị boolean

```rust
fn main() {
    let ready: bool = true;
    println!("{ready}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `true`.

**Thử lỗi:** thay `let ready: bool = true;` bằng `let ready: bool = 1;`. Số không phải bool.

## Liên hệ

- [[Knowledge/Rust/if|if]]: giải thích điều kiện và giá trị các nhánh; giúp hiểu cách dùng trong bool. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Type|Type]]: giải thích type và các thao tác hợp lệ; giúp hiểu cách dùng trong bool. Có thể đọc khi gặp phần liên quan.
