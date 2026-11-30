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

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — In chuỗi

```rust
fn main() {
    println!("hello");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `hello`.

**Thử lỗi:** thay `println!("hello");` bằng `println!("{}");`. Thiếu argument cho placeholder.

## Liên hệ

- [[Knowledge/Rust/Macro|Macro]]: giải thích lời gọi mở rộng tại thời điểm biên dịch; giúp hiểu cách dùng trong println macro. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Format string|Format string]]: giải thích placeholder trong định dạng; giúp hiểu cách dùng trong println macro. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Trait|Trait]]: giải thích hợp đồng khả năng của type; giúp hiểu cách dùng trong println macro. Có thể đọc khi gặp phần liên quan.
