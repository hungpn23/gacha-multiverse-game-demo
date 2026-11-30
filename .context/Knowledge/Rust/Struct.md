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

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Named struct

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

## Liên hệ

- [[Knowledge/Rust/Tuple|Tuple]]: giải thích nhóm giá trị theo vị trí; giúp hiểu cách dùng trong Struct. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Impl|Impl]]: giải thích nơi định nghĩa associated item hoặc triển khai trait; giúp hiểu cách dùng trong Struct. Có thể đọc khi gặp phần liên quan.
