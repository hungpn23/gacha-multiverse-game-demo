---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Shadowing

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Shadowing khai báo binding mới cùng tên, che binding cũ trong scope phù hợp. Nó khác gán lại một binding mutable: binding mới có thể có type khác và binding cũ vẫn có thể được nhìn thấy sau khi scope lồng kết thúc.

## Điểm cần nhớ

Shadowing tạo binding mới, kể cả khi cùng tên; nó không sửa binding trước. Binding mới trong block con chỉ che tên ở trong block đó.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Che tên cũ

```rust
fn main() {
    let score = 3;
    let score = score + 1;
    println!("{score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `4`.

**Thử lỗi:** thay `let score = score + 1;` bằng `let score = missing + 1;`. Tên missing không tồn tại.

## Ví dụ 2 — Đổi type

```rust
fn main() {
    let value = "123";
    let value = value.len();
    println!("{value}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `let value = value.len();` bằng `let value: bool = value.len();`. Độ dài không có type bool.

## Ví dụ 3 — Scope con

```rust
fn main() {
    let value = 1;
    {
        let value = 2;
        println!("{value}");
    }
    println!("{value}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `2`, rồi `1`.

**Thử lỗi:** thay `    let value = 2;` bằng `    let value: bool = 2;`. Số không khớp bool.

## Liên hệ

- [[Knowledge/Rust/Binding|Binding]]: giải thích tên gắn với giá trị và cách khai báo; giúp hiểu cách dùng trong Shadowing. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Scope|Scope]]: giải thích vùng một tên có thể được dùng; giúp hiểu cách dùng trong Shadowing. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Mutability|Mutability]]: giải thích quyền sửa binding hoặc dữ liệu; giúp hiểu cách dùng trong Shadowing. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Shadowing khác gán lại như thế nào?
2. Khi rời block, binding nào tiếp tục nhìn thấy?
