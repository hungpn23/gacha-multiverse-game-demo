---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Array

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Array `[T; N]` chứa số lượng N cố định các phần tử cùng kiểu T. Chỉ số bắt đầu từ 0. Truy cập vượt biên được kiểm tra; compiler có thể phát hiện một số chỉ số hằng, còn nhiều trường hợp khác gây panic khi chạy.

## Điểm cần nhớ

Array khác tuple: toàn bộ phần tử array cùng type và độ dài là một phần của type. Không giả định compiler phát hiện được mọi chỉ số sai; chỉ số phụ thuộc dữ liệu có thể panic khi chạy.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Truy cập phần tử

```rust
fn main() {
    let scores = [1, 2, 3];
    println!("{}", scores[0]);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `1`.

**Thử lỗi:** thay `scores[0]` bằng `scores[5]`. Compiler phát hiện chỉ số hằng vượt biên trong ví dụ này.

## Ví dụ 2 — Kiểu rõ ràng

```rust
fn main() {
    let scores: [i32; 2] = [2, 4];
    println!("{}", scores[1]);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `4`.

**Thử lỗi:** thay `[2, 4];` bằng `[2, 4, 6];`. Array ba phần tử không khớp type độ dài hai.

## Ví dụ 3 — Duyệt array

```rust
fn main() {
    let values = [1, 2, 3];
    let mut sum = 0;
    for value in values {
        sum += value;
    }
    println!("{sum}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `6`.

**Thử lỗi:** thay `sum += value;` bằng `sum += "x";`. Không thể cộng chuỗi vào số nguyên.

## Liên hệ

- [[Knowledge/Rust/for|for]]: giải thích duyệt phần tử; giúp hiểu cách dùng trong Array. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Tuple|Tuple]]: giải thích nhóm giá trị theo vị trí; giúp hiểu cách dùng trong Array. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Array khác tuple về kiểu phần tử thế nào?
2. Có phải mọi lỗi vượt biên đều được phát hiện khi biên dịch?
