---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Module

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Module nhóm định nghĩa vào namespace. `mod` khai báo module; path dùng `::` để đi tới item. Quyền truy cập giữa module được kiểm soát bằng visibility: item bên trong module mặc định private với module cha.

## Điểm cần nhớ

Một module tạo không gian tên để nhóm item. Việc import chỉ thay đổi tên có thể viết trong scope; nó không bỏ qua kiểm tra quyền truy cập.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Module bên trong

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

**Thử lỗi:** thay `pub fn hello()` bằng `fn hello()`. Hàm private không được gọi từ module cha.

## Liên hệ

- [[Knowledge/Rust/Visibility|Visibility]]: giải thích ranh giới truy cập item; giúp hiểu cách dùng trong Module. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Path|Path]]: giải thích đường dẫn `::`; giúp hiểu cách dùng trong Module. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/use|use]]: giải thích đưa tên từ path vào scope; giúp hiểu cách dùng trong Module. Có thể đọc khi gặp phần liên quan.
