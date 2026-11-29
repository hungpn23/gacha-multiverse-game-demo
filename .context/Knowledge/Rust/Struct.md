---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Struct

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`struct` định nghĩa một type tùy chỉnh. Named struct có field theo tên; tuple struct có field theo vị trí; unit-like struct không có field. Dù chứa String, một tuple struct riêng không tự trở thành String.

## Điểm cần nhớ

Field đặt tên giúp biểu diễn ý nghĩa dữ liệu; tuple struct phù hợp khi vị trí đủ rõ. Unit-like struct thường hữu ích làm dấu hiệu, nhưng bản thân việc khai báo không tự đăng ký vào hệ thống nào.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Named struct

```rust
fn main() {
    struct Player { score: i32 }
    let player = Player { score: 3 };
    println!("{}", player.score);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `Player { score: 3 }` bằng `Player { score: "3" }`. Field score cần i32.

## Ví dụ 2 — Tuple struct

```rust
fn main() {
    struct Name(String);
    let name = Name(String::from("Co"));
    println!("{}", name.0);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co`.

**Thử lỗi:** thay `name.0` bằng `name.1`. Tuple struct chỉ có field 0.

## Ví dụ 3 — Unit-like struct

```rust
fn main() {
    struct Player;
    let _player = Player;
    println!("ready");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `ready`.

**Thử lỗi:** thay `let _player = Player;` bằng `let _player = Player(1);`. Unit-like struct không nhận đối số như tuple struct.

## Liên hệ

- [[Knowledge/Rust/Tuple|Tuple]]: giải thích nhóm giá trị theo vị trí; giúp hiểu cách dùng trong Struct. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Impl|Impl]]: giải thích nơi định nghĩa associated item hoặc triển khai trait; giúp hiểu cách dùng trong Struct. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Ba dạng struct trong note khác nhau ra sao?
2. Tại sao Name và String là hai type khác nhau?
