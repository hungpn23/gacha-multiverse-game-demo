---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Visibility

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`pub` cho phép item được truy cập rộng hơn theo quy tắc visibility và đường dẫn của module. Một item public bên trong module private vẫn không thể truy cập qua đường dẫn bị chặn ở ngoài. Field của struct có visibility riêng.

## Điểm cần nhớ

Quyền truy cập được kiểm tra dọc đường dẫn: item có `pub` không giúp vượt qua module cha không thể truy cập. Named field cũng có visibility riêng với type bao quanh.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Function public

```rust
fn main() {
    mod greeting {
        pub fn hello() { println!("hello"); }
    }
    greeting::hello();
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `hello`.

**Thử lỗi:** thay `pub fn hello()` bằng `fn hello()`. Hàm private với module cha.

## Ví dụ 2 — Field public

```rust
fn main() {
    mod game {
        pub struct Score { pub value: i32 }
    }
    let score = game::Score { value: 4 };
    println!("{}", score.value);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `4`.

**Thử lỗi:** thay `pub value: i32` bằng `value: i32`. Field private không thể khởi tạo hoặc truy cập ngoài module.

## Ví dụ 3 — Module public

```rust
fn main() {
    mod outer {
        pub mod inner { pub fn value() -> i32 { 2 } }
    }
    println!("{}", outer::inner::value());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `2`.

**Thử lỗi:** thay `pub mod inner` bằng `mod inner`. Module private chặn đường dẫn từ bên ngoài.

## Liên hệ

- [[Knowledge/Rust/Module|Module]]: giải thích namespace và tổ chức item; giúp hiểu cách dùng trong Visibility. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Path|Path]]: giải thích đường dẫn `::`; giúp hiểu cách dùng trong Visibility. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. pub trên function có vượt qua một module cha private không?
2. Visibility của field và struct có độc lập không?
