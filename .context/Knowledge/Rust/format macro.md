---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# format macro

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`format!` tạo và trả một String từ format string; nó không tự in ra stdout. Placeholder và formatting rules tương tự `println!` trong các ví dụ cơ bản.

## Điểm cần nhớ

Kết quả là String mới có thể được lưu, nối thêm hoặc truyền đi. Khác `println!`, chỉ gọi `format!` không tự xuất văn bản ra terminal.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Tạo thông báo

```rust
fn main() {
    let score = 3;
    let text = format!("score={score}");
    println!("{text}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `score=3`.

**Thử lỗi:** thay `format!("score={score}")` bằng `format!("{} {}", score)`. Hai placeholder cần hai argument.

## Ví dụ 2 — Nhiều đối số

```rust
fn main() {
    let text = format!("{} {}", "Co", 3);
    println!("{text}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co 3`.

**Thử lỗi:** thay `format!("{} {}", "Co", 3)` bằng `format!("{} {}", "Co")`. Thiếu argument thứ hai.

## Ví dụ 3 — Debug

```rust
fn main() {
    let pair = (1, 2);
    let text = format!("{pair:?}");
    println!("{text}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `(1, 2)`.

**Thử lỗi:** thay `{pair:?}` bằng `{pair}`. Tuple không triển khai Display.

## Liên hệ

- [[Knowledge/Rust/Macro|Macro]]: giải thích lời gọi mở rộng tại thời điểm biên dịch; giúp hiểu cách dùng trong format macro. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Format string|Format string]]: giải thích placeholder trong định dạng; giúp hiểu cách dùng trong format macro. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/String|String]]: giải thích chuỗi UTF-8 có ownership; giúp hiểu cách dùng trong format macro. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. format! trả type gì?
2. Tại sao phải gọi println! nếu muốn in text tạo bởi format!?
