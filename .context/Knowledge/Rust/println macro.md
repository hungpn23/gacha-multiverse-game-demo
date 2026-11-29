---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# println macro

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`println!` là macro in văn bản đã định dạng ra stdout và thêm dòng mới. Các placeholder trong format string phải khớp argument hoặc tên được capture. Dùng `{:?}` cho kiểu có Debug; `{}` yêu cầu Display.

## Điểm cần nhớ

Mỗi lời gọi thêm newline sau dữ liệu được định dạng. Placeholder và số lượng argument được compiler kiểm tra; `{:?}` dành cho Debug thay vì Display.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — In chuỗi

```rust
fn main() {
    println!("hello");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `hello`.

**Thử lỗi:** thay `println!("hello");` bằng `println!("{}");`. Thiếu argument cho placeholder.

## Ví dụ 2 — Capture binding

```rust
fn main() {
    let name = "Co";
    println!("Hello {name}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Hello Co`.

**Thử lỗi:** thay `Hello {name}` bằng `Hello {missing}`. Không có binding missing trong scope.

## Ví dụ 3 — Debug tuple

```rust
fn main() {
    let pair = (1, 2);
    println!("{pair:?}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `(1, 2)`.

**Thử lỗi:** thay `{pair:?}` bằng `{pair}`. Tuple không triển khai Display cho định dạng mặc định.

## Liên hệ

- [[Knowledge/Rust/Macro|Macro]]: giải thích lời gọi mở rộng tại thời điểm biên dịch; giúp hiểu cách dùng trong println macro. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Format string|Format string]]: giải thích placeholder trong định dạng; giúp hiểu cách dùng trong println macro. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Trait|Trait]]: giải thích hợp đồng khả năng của type; giúp hiểu cách dùng trong println macro. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. println! khác format! thế nào?
2. Tại sao tuple thường dùng {:?}?
