---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# break

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`break` kết thúc vòng lặp gần nhất; các statement sau break trong cùng lần lặp không được thực hiện. Nó không thoát khỏi toàn bộ function. Vòng lặp lồng nhau có thể dùng label để chỉ rõ vòng cần thoát.

## Điểm cần nhớ

`break` trong vòng lặp lồng nhau mặc định tác động vòng gần nhất. Trong `loop`, `break value` còn có thể cung cấp giá trị cho expression của loop.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Dừng khi gặp giá trị

```rust
fn main() {
    for value in [1, 2, 3] {
        if value == 2 { break; }
        println!("{value}");
    }
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `1`.

**Thử lỗi:** thay `if value == 2` bằng `if value`. Điều kiện if phải là bool.

## Ví dụ 2 — Thoát loop

```rust
fn main() {
    let mut number = 0;
    loop {
        number += 1;
        if number == 2 { break; }
    }
    println!("{number}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `2`.

**Thử lỗi:** thay `let mut number = 0;` bằng `let number = 0;`. number cần mutable để tăng.

## Ví dụ 3 — Break trả giá trị

```rust
fn main() {
    let answer: i32 = loop {
        break 7;
    };
    println!("{answer}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `7`.

**Thử lỗi:** thay `break 7;` bằng `break "seven";`. Kiểu i32 đã khai báo không nhận giá trị chuỗi được trả bởi break.

## Liên hệ

- [[Knowledge/Rust/for|for]]: giải thích duyệt phần tử; giúp hiểu cách dùng trong break. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/if|if]]: giải thích điều kiện và giá trị các nhánh; giúp hiểu cách dùng trong break. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Expression|Expression]]: giải thích biểu thức tạo giá trị; giúp hiểu cách dùng trong break. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. break dừng vòng nào nếu vòng lặp lồng nhau?
2. break trong loop có thể trả giá trị không?
