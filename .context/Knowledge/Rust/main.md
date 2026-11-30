---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# main

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`fn main()` là điểm bắt đầu của executable Rust thông thường. Các statement trong thân được chạy khi chương trình bắt đầu; signature main có những dạng được hỗ trợ và ví dụ cơ bản không nhận parameter.

## Điểm cần nhớ

Đây là entry point, còn các hàm khai báo bên trong hoặc ngoài nó chỉ chạy khi được gọi hay được framework gọi. Lỗi biên dịch vẫn cần sửa trước khi chương trình có thể bắt đầu.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Chương trình tối thiểu

```rust
fn main() {
    println!("ready");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `ready`.

**Thử lỗi:** thay `println!("ready");` bằng `println!("{}");`. Thiếu argument cho macro in.

## Liên hệ

- [[Knowledge/Rust/Function|Function]]: giải thích tham số, lời gọi và kết quả hàm; giúp hiểu cách dùng trong main. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Statement|Statement]]: giải thích statement và dấu chấm phẩy; giúp hiểu cách dùng trong main. Có thể đọc khi gặp phần liên quan.
