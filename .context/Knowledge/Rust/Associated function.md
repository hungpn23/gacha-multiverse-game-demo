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

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Constructor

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

## Liên hệ

- [[Knowledge/Rust/Impl|Impl]]: giải thích nơi định nghĩa associated item hoặc triển khai trait; giúp hiểu cách dùng trong Associated function. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Method|Method]]: giải thích function có receiver; giúp hiểu cách dùng trong Associated function. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Path|Path]]: giải thích đường dẫn `::`; giúp hiểu cách dùng trong Associated function. Có thể đọc khi gặp phần liên quan.
