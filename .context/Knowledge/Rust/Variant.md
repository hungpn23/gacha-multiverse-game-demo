---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Variant

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Variant là một trường hợp được khai báo trong enum; nó có thể không mang dữ liệu hoặc mang dữ liệu theo kiểu xác định. Đường dẫn `Enum::Variant` tạo hoặc tham chiếu variant theo ngữ cảnh; match giúp xử lý các trường hợp.

## Điểm cần nhớ

Enum name là type; variant là trường hợp cụ thể thuộc type đó. Dữ liệu đi kèm variant có thể được tách ra qua pattern phù hợp.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Không dữ liệu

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

**Thử lỗi:** thay `State::Ready` bằng `State::Missing`. State không có variant Missing.

## Ví dụ 2 — Có dữ liệu

```rust
fn main() {
    enum Event { Score(i32) }
    let Event::Score(score) = Event::Score(3);
    println!("{score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `Event::Score(3)` bằng `Event::Score("3")`. Score cần i32.

## Ví dụ 3 — Phân nhánh

```rust
fn main() {
    enum State { Ready, Done }
    let state = State::Done;
    let result = match state { State::Ready => 1, State::Done => 2 };
    println!("{result}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `2`.

**Thử lỗi:** thay `, State::Done => 2` bằng ``. Match thiếu trường hợp Done. ## Liên hệ - [[Knowledge/Rust/Enum|Enum]]: giải thích type gồm các variant; giúp hiểu cách dùng trong Variant. Có thể đọc khi gặp phần liên quan. - [[Knowledge/Rust/Path|Path]]: giải thích đường dẫn `::`; giúp hiểu cách dùng trong Variant. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Destructuring|Destructuring]]: giải thích dùng pattern để tách giá trị; giúp hiểu cách dùng trong Variant. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Variant có thể chứa dữ liệu không?
2. Vì sao match cần bao phủ mọi trường hợp?
