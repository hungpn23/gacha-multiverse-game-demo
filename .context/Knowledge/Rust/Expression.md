---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Expression

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Expression là đoạn mã tạo ra một giá trị. Block và `if` cũng có thể là expression. Biểu thức cuối block không có `;` quyết định giá trị block; thêm `;` biến nó thành statement và block có thể trả unit.

## Điểm cần nhớ

Ví dụ `2 + 3` là expression có giá trị. Một block có thể chứa nhiều statement và kết thúc bằng expression; dấu `;` ở expression cuối thay đổi kết quả của block.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Phép tính

```rust
fn main() {
    let total = 2 + 3;
    println!("{total}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5`.

**Thử lỗi:** thay `let total = 2 + 3;` bằng `let total: i32 = "2";`. Giá trị chuỗi không khớp kiểu i32.

## Liên hệ

- [[Knowledge/Rust/Function|Function]]: giải thích tham số, lời gọi và kết quả hàm; giúp hiểu cách dùng trong Expression. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/if|if]]: giải thích điều kiện và giá trị các nhánh; giúp hiểu cách dùng trong Expression. Có thể đọc khi gặp phần liên quan.
