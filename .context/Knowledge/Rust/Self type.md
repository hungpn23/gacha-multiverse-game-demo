---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Self type

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`Self` viết hoa là tên thay thế cho type đang được triển khai trong `impl` hoặc trait. Nó có thể xuất hiện trong type trả về hoặc constructor; không nhầm với `self` là receiver của method.

## Điểm cần nhớ

Trong `impl Score`, `Self` thay cho type `Score`, giúp tránh lặp tên khi khai báo type trả về. `self` viết thường là giá trị receiver, vì Rust phân biệt chữ hoa và chữ thường.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Giá trị trả về

```rust
fn main() {
    struct Score(i32);
    impl Score { fn new(value: i32) -> Self { Self(value) } }
    let score = Score::new(3);
    println!("{}", score.0);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `Self(value)` bằng `Self("3")`. Field của Score cần i32.

## Ví dụ 2 — Một constructor khác

```rust
fn main() {
    struct Score(i32);
    impl Score { fn zero() -> Self { Self(0) } }
    let score = Score::zero();
    println!("{}", score.0);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `0`.

**Thử lỗi:** thay `fn zero() -> Self` bằng `fn zero() -> bool`. Body trả Score nhưng chữ ký yêu cầu bool.

## Ví dụ 3 — Method trả Self

```rust
fn main() {
    struct Score(i32);
    impl Score { fn next(&self) -> Self { Self(self.0 + 1) } }
    let score = Score(3);
    let next = score.next();
    println!("{}", next.0);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `4`.

**Thử lỗi:** thay `Self(self.0 + 1)` bằng `Self("wrong")`. Constructor Score cần i32.

## Liên hệ

- [[Knowledge/Rust/Impl|Impl]]: giải thích nơi định nghĩa associated item hoặc triển khai trait; giúp hiểu cách dùng trong Self type. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/self receiver|self receiver]]: giải thích receiver của method; giúp hiểu cách dùng trong Self type. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Self đại diện type nào trong ví dụ?
2. Vì sao Self và self không thể dùng thay thế tùy ý?
