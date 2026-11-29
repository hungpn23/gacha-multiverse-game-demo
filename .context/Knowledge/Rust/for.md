---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# for

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`for pattern in iterable` duyệt lần lượt các phần tử của iterator hoặc giá trị có thể chuyển thành iterator. Pattern đặt tên phần tử; khi duyệt `&array`, mỗi phần tử thường là reference. Cách sở hữu các phần tử phụ thuộc vào iterable được truyền vào.

## Điểm cần nhớ

`for value in values` và `for value in &values` có thể khác về ownership của phần tử. Ví dụ sau mượn array, vì vậy phần tử là reference và `*value` đọc giá trị.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Duyệt giá trị

```rust
fn main() {
    let values = [1, 2, 3];
    for value in values {
        println!("{value}");
    }
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `1`, rồi `2`, rồi `3`.

**Thử lỗi:** thay `for value in values` bằng `for value in 1`. Số nguyên không phải iterable.

## Ví dụ 2 — Tính tổng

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

**Thử lỗi:** thay `let mut sum = 0;` bằng `let sum = 0;`. Không thể sửa sum bất biến.

## Ví dụ 3 — Duyệt reference

```rust
fn main() {
    let values = [1, 2];
    for value in &values {
        println!("{}", *value);
    }
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `1`, rồi `2`.

**Thử lỗi:** thay `for value in &values` bằng `for value in true`. bool không phải iterable.

## Liên hệ

- [[Knowledge/Rust/Array|Array]]: giải thích dãy cùng type có độ dài cố định; giúp hiểu cách dùng trong for. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Dereference|Dereference]]: giải thích truy cập giá trị qua reference; giúp hiểu cách dùng trong for. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/break|break]]: giải thích thoát vòng lặp; giúp hiểu cách dùng trong for. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Duyệt &values trả giá trị hay reference?
2. Vì sao sum cần mut?
