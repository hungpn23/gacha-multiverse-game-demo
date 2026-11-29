---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Enum

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`enum` định nghĩa type có các variant. Mỗi giá trị là một variant; variant có thể không mang dữ liệu hoặc mang dữ liệu. Dùng `Enum::Variant` để tạo, và `match` để xử lý theo từng trường hợp.

## Điểm cần nhớ

Mỗi giá trị enum đang ở đúng một variant. Với `match`, compiler kiểm tra các trường hợp được bao phủ; dữ liệu variant mang theo có type được khai báo tại định nghĩa.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Variant không dữ liệu

```rust
fn main() {
    #[derive(Debug)]
    enum State { Ready, Done }
    let state = State::Ready;
    println!("{state:?}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Ready`.

**Thử lỗi:** thay `State::Ready;` bằng `State::Missing;`. State không có variant Missing.

## Ví dụ 2 — Variant có dữ liệu

```rust
fn main() {
    enum ResultValue { Points(i32) }
    let value = ResultValue::Points(3);
    let ResultValue::Points(points) = value;
    println!("{points}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `ResultValue::Points(3)` bằng `ResultValue::Points("3")`. Variant Points yêu cầu i32.

## Ví dụ 3 — Xử lý variant

```rust
fn main() {
    enum State { Ready, Done }
    let state = State::Done;
    let text = match state { State::Ready => "ready", State::Done => "done" };
    println!("{text}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `done`.

**Thử lỗi:** thay `, State::Done => "done"` bằng ``. Match không xử lý đầy đủ variant Done. ## Liên hệ - [[Knowledge/Rust/Path|Path]]: giải thích đường dẫn `::`; giúp hiểu cách dùng trong Enum. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Destructuring|Destructuring]]: giải thích dùng pattern để tách giá trị; giúp hiểu cách dùng trong Enum. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Variant có thể mang dữ liệu gì?
2. Vì sao match phải xử lý đủ trường hợp?
