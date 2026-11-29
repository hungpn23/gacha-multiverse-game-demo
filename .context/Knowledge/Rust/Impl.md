---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Impl

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`impl` gắn associated item với một type; `impl Trait for Type` triển khai trait cho type đó. Function không nhận self gọi qua `Type::name`; method nhận self có thể gọi trên instance. `Self` viết hoa chỉ type đang được triển khai.

## Điểm cần nhớ

`impl Score` thêm associated item cho Score; `impl Trait for Score` đáp ứng hợp đồng Trait. Một method có receiver, còn constructor như `Score::new` không cần instance sẵn có.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Method

```rust
fn main() {
    struct Score(i32);
    impl Score {
        fn value(&self) -> i32 { self.0 }
    }
    let score = Score(3);
    println!("{}", score.value());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `score.value()` bằng `score.missing()`. Score không có method missing.

## Ví dụ 2 — Associated function

```rust
fn main() {
    struct Score(i32);
    impl Score {
        fn new(value: i32) -> Self { Self(value) }
    }
    let score = Score::new(4);
    println!("{}", score.0);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `4`.

**Thử lỗi:** thay `Score::new(4)` bằng `Score::new("4")`. new yêu cầu i32.

## Ví dụ 3 — Triển khai trait

```rust
fn main() {
    trait Value { fn value(&self) -> i32; }
    struct Score(i32);
    impl Value for Score {
        fn value(&self) -> i32 { self.0 }
    }
    let score = Score(5);
    println!("{}", score.value());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5`.

**Thử lỗi:** thay `fn value(&self) -> i32 { self.0 }` bằng `fn value(&self) -> bool { true }`. Chữ ký method không khớp trait Value.

## Liên hệ

- [[Knowledge/Rust/Trait|Trait]]: giải thích hợp đồng khả năng của type; giúp hiểu cách dùng trong Impl. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Method|Method]]: giải thích function có receiver; giúp hiểu cách dùng trong Impl. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Associated function|Associated function]]: giải thích function gắn với type; giúp hiểu cách dùng trong Impl. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. impl Type và impl Trait for Type khác nhau thế nào?
2. Khi nào dùng Type::new thay vì gọi trên instance?
