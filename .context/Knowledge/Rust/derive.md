---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# derive

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`#[derive(...)]` yêu cầu compiler tạo implementation của những trait hỗ trợ derive dựa trên cấu trúc type. Trait như Debug, Clone, Copy có yêu cầu riêng với field; không thể suy ra mọi trait tùy ý đều có thể derive.

## Điểm cần nhớ

Với struct chứa field không hỗ trợ trait cần derive, compiler có thể từ chối derive. Debug chủ yếu hỗ trợ trình bày phục vụ debug; Clone và Copy liên quan đến sao chép.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Debug

```rust
fn main() {
    #[derive(Debug)]
    struct Score(i32);
    println!("{:?}", Score(3));
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Score(3)`.

**Thử lỗi:** thay `#[derive(Debug)]` bằng ``. Score thiếu Debug khi in bằng {:?}.

## Liên hệ

- [[Knowledge/Rust/Attribute|Attribute]]: giải thích metadata và chỉ dẫn gắn với item; giúp hiểu cách dùng trong derive. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Trait|Trait]]: giải thích hợp đồng khả năng của type; giúp hiểu cách dùng trong derive. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Copy|Copy]]: giải thích sao chép ngầm của type phù hợp; giúp hiểu cách dùng trong derive. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Clone|Clone]]: giải thích tạo bản sao tường minh; giúp hiểu cách dùng trong derive. Có thể đọc khi gặp phần liên quan.
