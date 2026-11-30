---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Return

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`return` kết thúc function hiện tại và trả expression theo sau. Với block của function, expression cuối không có `;` cũng có thể là kết quả. Kiểu trả về phải khớp chữ ký function.

## Điểm cần nhớ

Không phải mọi function cần `return` tường minh. Trong function có type trả về, expression cuối không có dấu chấm phẩy và mọi nhánh trả sớm cần phù hợp type khai báo.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Return tường minh

```rust
fn main() {
    fn add(a: i32, b: i32) -> i32 {
        return a + b;
    }
    println!("{}", add(2, 3));
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5`.

**Thử lỗi:** thay `return a + b;` bằng `return "five";`. Chuỗi không khớp kiểu i32.

## Liên hệ

- [[Knowledge/Rust/Function|Function]]: giải thích tham số, lời gọi và kết quả hàm; giúp hiểu cách dùng trong Return. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Expression|Expression]]: giải thích biểu thức tạo giá trị; giúp hiểu cách dùng trong Return. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Unit|Unit]]: giải thích type và giá trị `()`; giúp hiểu cách dùng trong Return. Có thể đọc khi gặp phần liên quan.
