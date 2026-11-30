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

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Điều kiện

```rust
fn main() {
    let score = 5;
    if score > 3 { println!("ok"); }
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `ok`.

**Thử lỗi:** thay `if score > 3` bằng `if score`. Số nguyên không phải bool.

## Liên hệ

- [[Knowledge/Rust/bool|bool]]: giải thích type của điều kiện; giúp hiểu cách dùng trong if. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Expression|Expression]]: giải thích biểu thức tạo giá trị; giúp hiểu cách dùng trong if. Có thể đọc khi gặp phần liên quan.
