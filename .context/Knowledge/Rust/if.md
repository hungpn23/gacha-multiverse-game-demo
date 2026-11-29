---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# if

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`if` chọn nhánh dựa trên điều kiện bool; Rust không tự chuyển số hay chuỗi thành bool. `if` là expression nên có thể trả giá trị khi các nhánh có type tương thích. Dùng `else` khi cần xác định giá trị cho trường hợp còn lại.

## Điểm cần nhớ

Khác JavaScript, `if 0` không hợp lệ vì số không tự chuyển thành bool. Khi if dùng làm expression, các nhánh cần tạo giá trị có type tương thích.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Điều kiện

```rust
fn main() {
    let score = 5;
    if score > 3 { println!("ok"); }
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `ok`.

**Thử lỗi:** thay `if score > 3` bằng `if score`. Số nguyên không phải bool.

## Ví dụ 2 — If else trả giá trị

```rust
fn main() {
    let score = 2;
    let result = if score > 3 { "pass" } else { "wait" };
    println!("{result}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `wait`.

**Thử lỗi:** thay `else { "wait" }` bằng `else { 0 }`. Hai nhánh có type khác nhau.

## Ví dụ 3 — So sánh bằng

```rust
fn main() {
    let value = 2;
    if value == 2 { println!("equal"); }
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `equal`.

**Thử lỗi:** thay `if value == 2` bằng `if value = 2`. Phép gán không tạo bool dùng làm điều kiện.

## Liên hệ

- [[Knowledge/Rust/bool|bool]]: giải thích type của điều kiện; giúp hiểu cách dùng trong if. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Expression|Expression]]: giải thích biểu thức tạo giá trị; giúp hiểu cách dùng trong if. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Vì sao không thể dùng if 1?
2. Khi dùng if để gán giá trị, hai nhánh phải phù hợp thế nào?
