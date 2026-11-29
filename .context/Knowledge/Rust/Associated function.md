---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Associated function

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Associated function được định nghĩa trong `impl` và gắn với type. Function không có receiver thường được gọi bằng `Type::name(...)`, ví dụ constructor `new`; method có receiver là một loại associated function được gọi trên giá trị.

## Điểm cần nhớ

Trong `Score::new(3)`, `Score` là type còn `new` là associated function. Không thể gọi một associated function không receiver như method trên instance chỉ vì nó nằm trong impl.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Constructor

```rust
fn main() {
    struct Score(i32);
    impl Score { fn new(value: i32) -> Self { Self(value) } }
    let score = Score::new(5);
    println!("{}", score.0);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5`.

**Thử lỗi:** thay `Score::new(5)` bằng `Score::new("5")`. new nhận i32, không phải chuỗi.

## Ví dụ 2 — Không cần instance

```rust
fn main() {
    struct Game;
    impl Game { fn title() -> &'static str { "arena" } }
    println!("{}", Game::title());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `arena`.

**Thử lỗi:** thay `Game::title()` bằng `Game::missing()`. Game không có associated function missing.

## Ví dụ 3 — Từ thư viện chuẩn

```rust
fn main() {
    let text = String::from("Co");
    println!("{text}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co`.

**Thử lỗi:** thay `String::from("Co")` bằng `String::missing("Co")`. String không có function missing.

## Liên hệ

- [[Knowledge/Rust/Impl|Impl]]: giải thích nơi định nghĩa associated item hoặc triển khai trait; giúp hiểu cách dùng trong Associated function. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Method|Method]]: giải thích function có receiver; giúp hiểu cách dùng trong Associated function. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Path|Path]]: giải thích đường dẫn `::`; giúp hiểu cách dùng trong Associated function. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Vì sao gọi Score::new mà không cần instance?
2. Method khác associated function không receiver thế nào?
