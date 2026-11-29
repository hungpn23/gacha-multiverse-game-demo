---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# UTF-8

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

UTF-8 là cách mã hóa Unicode thành byte; một scalar value có thể chiếm một đến bốn byte. `String::len` đo byte còn `.chars()` duyệt Unicode scalar values, không nhất thiết trùng số ký tự người dùng nhìn thấy (grapheme).

## Điểm cần nhớ

Ví dụ `Cò` có hai Unicode scalar values và ba byte: `C` một byte, `ò` hai byte. Dùng `.chars()` khi cần scalar values; để đếm grapheme người nhìn thấy cần xử lý riêng.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Đếm byte

```rust
fn main() {
    let text = "Cò";
    println!("{}", text.len());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `text.len()` bằng `text[0]`. Compiler từ chối index trực tiếp chuỗi bằng số nguyên, vì vị trí byte không nhất thiết tương ứng một ký tự.

## Ví dụ 2 — Đếm scalar

```rust
fn main() {
    let text = "Cò";
    let characters = text.chars();
    println!("{}", characters.count());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `2`.

**Thử lỗi:** thay `text.chars()` bằng `text.chars(1)`. Compiler báo chars không nhận argument; việc chọn ký tự cần thao tác riêng trên iterator.

## Ví dụ 3 — Độ dài ASCII

```rust
fn main() {
    let text = "Rust";
    println!("{}", text.len());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `4`.

**Thử lỗi:** thay `text.len()` bằng `text[0]`. Compiler không cho index chuỗi bằng số nguyên kể cả khi nội dung chỉ gồm ASCII.

## Liên hệ

- [[Knowledge/Rust/String|String]]: giải thích chuỗi UTF-8 có ownership; giúp hiểu cách dùng trong UTF-8. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/String slice|String slice]]: giải thích góc nhìn mượn `&str`; giúp hiểu cách dùng trong UTF-8. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Byte count và số scalar khác nhau ra sao?
2. Vì sao số scalar không luôn là số ký tự người dùng nhìn thấy?
