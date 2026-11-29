---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Type inference

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Type inference là compiler suy luận kiểu từ giá trị và ngữ cảnh, chẳng hạn `let count = 3`. Các kiểu vẫn được kiểm tra tĩnh; có lúc cần annotation để giải quyết sự mơ hồ hoặc để làm rõ contract.

## Điểm cần nhớ

Compiler suy luận từ literal, lời gọi, annotation và các phép dùng sau đó. Nếu nhiều lựa chọn vẫn hợp lệ, compiler có thể yêu cầu ông ghi type tường minh.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Suy luận số

```rust
fn main() {
    let count = 3;
    let next = count + 1;
    println!("{next}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `4`.

**Thử lỗi:** thay `count + 1` bằng `count + "1"`. Số và chuỗi không có phép cộng tương ứng.

## Ví dụ 2 — Ngữ cảnh xác định type

```rust
fn main() {
    let value: u8 = 4;
    println!("{value}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `4`.

**Thử lỗi:** thay `let value: u8 = 4;` bằng `let value: u8 = "4";`. Chuỗi không khớp u8.

## Ví dụ 3 — Hàm trả type

```rust
fn main() {
    fn value() -> i32 { 3 }
    let score = value();
    println!("{score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `let score = value();` bằng `let score: bool = value();`. Kiểu suy từ giá trị trả về là i32, không khớp bool.

## Liên hệ

- [[Knowledge/Rust/Type|Type]]: giải thích type và các thao tác hợp lệ; giúp hiểu cách dùng trong Type inference. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Binding|Binding]]: giải thích tên gắn với giá trị và cách khai báo; giúp hiểu cách dùng trong Type inference. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Generic|Generic]]: giải thích type parameter và bound; giúp hiểu cách dùng trong Type inference. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Suy luận type có bỏ kiểm tra type không?
2. Khi nào cần ghi type tường minh?
