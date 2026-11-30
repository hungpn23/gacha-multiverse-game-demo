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

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Variant không dữ liệu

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
