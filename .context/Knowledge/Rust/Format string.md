---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Format string

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Format string là literal hướng dẫn macro định dạng: `{}` nhận argument theo vị trí, `{name}` có thể capture binding, và `{:?}` yêu cầu Debug. Cặp `{{` và `}}` tạo dấu ngoặc nhọn literal.

## Điểm cần nhớ

Số lượng placeholder vị trí và argument phải phù hợp. `{name}` lấy binding có thể nhìn thấy trong scope; dấu ngoặc muốn xuất nguyên văn cần escape thành `{{` và `}}`.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Theo vị trí

```rust
fn main() {
    println!("{} {}", "Co", 3);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co 3`.

**Thử lỗi:** thay `println!("{} {}", "Co", 3);` bằng `println!("{} {}", "Co");`. Số placeholder không khớp argument.

## Ví dụ 2 — Capture tên

```rust
fn main() {
    let score = 3;
    println!("score={score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `score=3`.

**Thử lỗi:** thay `{score}` bằng `{missing}`. Không có binding missing.

## Ví dụ 3 — Ngoặc nhọn literal

```rust
fn main() {
    println!("{{ready}}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `{ready}`.

**Thử lỗi:** thay `{{ready}}` bằng `{ready}`. Compiler tìm binding ready không tồn tại.

## Liên hệ

- [[Knowledge/Rust/Macro|Macro]]: giải thích lời gọi mở rộng tại thời điểm biên dịch; giúp hiểu cách dùng trong Format string. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/println macro|println macro]]: giải thích in giá trị đã định dạng; giúp hiểu cách dùng trong Format string. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/format macro|format macro]]: giải thích tạo chuỗi đã định dạng; giúp hiểu cách dùng trong Format string. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Khác biệt giữa {} và {:?} là gì?
2. Muốn in dấu { literal thì viết thế nào?
