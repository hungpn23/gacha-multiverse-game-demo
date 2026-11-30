---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Generic

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Generic cho phép định nghĩa type hoặc function với tham số type. Trong `Boxed<T>`, T là type parameter; trong `Boxed<i32>`, i32 là type argument. Trait bound có thể giới hạn các thao tác được phép trên T.

## Điểm cần nhớ

`T` là tên quy ước, không phải type cụ thể. Phần thân function generic chỉ được dùng những thao tác được bảo đảm cho mọi T thỏa bound; không thể gọi tùy ý method của một type cụ thể.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Generic struct

```rust
fn main() {
    struct Boxed<T>(T);
    let number = Boxed(3);
    let name = Boxed("Co");
    println!("{} {}", number.0, name.0);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3 Co`.

**Thử lỗi:** thay `let number = Boxed(3);` bằng `let number: Boxed<i32> = Boxed("3");`. Argument &str không khớp i32.

## Liên hệ

- [[Knowledge/Rust/Trait|Trait]]: giải thích hợp đồng khả năng của type; giúp hiểu cách dùng trong Generic. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Struct|Struct]]: giải thích type tùy chỉnh với các field; giúp hiểu cách dùng trong Generic. Có thể đọc khi gặp phần liên quan.
