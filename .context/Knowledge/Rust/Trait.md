---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Trait

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Trait mô tả các khả năng mà type có thể triển khai: các method và associated item theo hợp đồng trait. `impl Trait for Type` cung cấp implementation. Trait có thể dùng để ràng buộc generic; không nên coi nó giống hoàn toàn interface TypeScript.

## Điểm cần nhớ

Trait khai báo khả năng; implementation là cách type cụ thể đáp ứng khả năng đó. Định dạng `{:?}` cần Debug, còn `{}` thường cần Display; hai trait phục vụ các mục đích khác nhau.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Khai báo và triển khai

```rust
fn main() {
    trait Describe {
        fn describe(&self) -> &str;
    }
    struct Player;
    impl Describe for Player {
        fn describe(&self) -> &str { "player" }
    }
    let player = Player;
    println!("{}", player.describe());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `player`.

**Thử lỗi:** thay `fn describe(&self) -> &str { "player" }` bằng `fn describe(&self) -> i32 { 1 }`. Chữ ký implementation không khớp trait.

## Ví dụ 2 — Trait bound

```rust
fn main() {
    fn show<T: std::fmt::Display>(value: T) {
        println!("{value}");
    }
    show(3);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `show(3);` bằng `show((3, 4));`. Tuple không triển khai Display cần thiết.

## Ví dụ 3 — Debug derive

```rust
fn main() {
    #[derive(Debug)]
    struct Score(i32);
    let score = Score(3);
    println!("{score:?}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Score(3)`.

**Thử lỗi:** thay `#[derive(Debug)]` bằng ``. Score không triển khai Debug nên không in được bằng định dạng debug.

## Liên hệ

- [[Knowledge/Rust/Impl|Impl]]: giải thích nơi định nghĩa associated item hoặc triển khai trait; giúp hiểu cách dùng trong Trait. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Generic|Generic]]: giải thích type parameter và bound; giúp hiểu cách dùng trong Trait. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/derive|derive]]: giải thích sinh implementation của trait hỗ trợ; giúp hiểu cách dùng trong Trait. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Trait bound ràng buộc điều gì?
2. Vì sao Debug khác Display?
