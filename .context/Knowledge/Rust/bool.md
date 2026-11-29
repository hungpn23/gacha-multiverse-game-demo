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

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Giá trị boolean

```rust
fn main() {
    let ready: bool = true;
    println!("{ready}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `true`.

**Thử lỗi:** thay `let ready: bool = true;` bằng `let ready: bool = 1;`. Số không phải bool.

## Ví dụ 2 — So sánh

```rust
fn main() {
    let score = 3;
    let passed = score > 2;
    println!("{passed}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `true`.

**Thử lỗi:** thay `let passed = score > 2;` bằng `let passed: i32 = score > 2;`. So sánh trả bool, không phải i32.

## Ví dụ 3 — Phủ định

```rust
fn main() {
    let ready = false;
    println!("{}", !ready);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `true`.

**Thử lỗi:** thay `let ready = false;` bằng `let ready: bool = "false";`. String literal không phải bool.

## Liên hệ

- [[Knowledge/Rust/if|if]]: giải thích điều kiện và giá trị các nhánh; giúp hiểu cách dùng trong bool. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Type|Type]]: giải thích type và các thao tác hợp lệ; giúp hiểu cách dùng trong bool. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Hai giá trị bool là gì?
2. Số 0 có tự trở thành false trong if không?
