---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Binding

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`let` tạo binding: một tên gắn với giá trị. Tên này chỉ dùng được trong phạm vi khai báo. Kiểu được suy luận hoặc ghi sau dấu `:`; đây vẫn là kiểm tra kiểu tĩnh, khác biến JavaScript có thể chứa giá trị thuộc nhiều kiểu.

## Điểm cần nhớ

`let` khai báo tên mới; `let x = ...` lần thứ hai tạo binding mới và có thể thay đổi type. Điều này khác với phép gán `x = ...`, chỉ hợp lệ khi binding cho phép sửa.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Khai báo

```rust
fn main() {
    let score = 10;
    println!("{score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `10`.

**Thử lỗi:** thay `let score = 10;` bằng `let score = ;`. Thiếu biểu thức khởi tạo nên compiler báo lỗi cú pháp.

## Liên hệ

- [[Knowledge/Rust/Scope|Scope]]: giải thích vùng một tên có thể được dùng; giúp hiểu cách dùng trong Binding. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Mutability|Mutability]]: giải thích quyền sửa binding hoặc dữ liệu; giúp hiểu cách dùng trong Binding. Có thể đọc khi gặp phần liên quan.
