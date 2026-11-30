---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Glob import

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Glob import có dạng `use module::*` để đưa các item có thể truy cập vào scope. Dấu `*` trong vị trí này khác phép dereference. Glob tiện cho nhóm tên được chọn sẵn nhưng có thể khiến nguồn gốc tên khó thấy và gây xung đột.

## Điểm cần nhớ

Glob chỉ đưa các item có thể truy cập vào scope; nó không thay đổi quyền truy cập. Khi tên dễ xung đột, import tường minh giúp người đọc thấy nguồn gốc.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Import tất cả

```rust
fn main() {
    mod values { pub const A: i32 = 1; pub const B: i32 = 2; }
    use values::*;
    println!("{} {}", A, B);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `1 2`.

**Thử lỗi:** thay `use values::*;` bằng `use values::A;`. B không còn được đưa vào scope.

## Liên hệ

- [[Knowledge/Rust/use|use]]: giải thích đưa tên từ path vào scope; giúp hiểu cách dùng trong Glob import. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Visibility|Visibility]]: giải thích ranh giới truy cập item; giúp hiểu cách dùng trong Glob import. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Dereference|Dereference]]: giải thích truy cập giá trị qua reference; giúp hiểu cách dùng trong Glob import. Có thể đọc khi gặp phần liên quan.
