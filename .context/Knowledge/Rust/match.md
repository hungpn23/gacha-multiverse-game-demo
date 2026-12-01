---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# match

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`match` so sánh một giá trị với các pattern theo thứ tự và chạy nhánh đầu phù hợp. Compiler yêu cầu bao phủ các trường hợp có thể có; `_` nhận những trường hợp còn lại. Game match kết quả đọc file và parse kỷ lục.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`; với từng ví dụ, chép toàn bộ code vào `tmp/review-knowledge.rs`, rồi chạy `rustc --edition 2024 tmp/review-knowledge.rs -o tmp/review-knowledge && ./tmp/review-knowledge`. Mỗi ví dụ là một chương trình độc lập, giản lược từ ý tưởng trong game và không cần Bevy.

## Ví dụ 1 — Chọn trạng thái

```rust
fn main() {
    let row = 2;
    let label = match row { 0 => "start", _ => "other" };
    println!("{label}");
}
```

Kết quả dự kiến: `other`.

**Thử lỗi compiler:** Xóa nhánh `_`: không bao phủ toàn bộ giá trị số nguyên.

## Ví dụ 2 — Lấy giá trị

```rust
fn main() {
    let hop = Some(1);
    match hop { Some(n) => println!("{n}"), None => println!("none") }
}
```

Kết quả dự kiến: `1`.

**Thử lỗi compiler:** Xóa nhánh `None`: match không đầy đủ.

## Ví dụ 3 — Nhánh có điều kiện

```rust
fn main() {
    let score = 5;
    let label = match score { n if n > 0 => "positive", _ => "other" };
    println!("{label}");
}
```

Kết quả dự kiến: `positive`.

**Thử lỗi compiler:** Bỏ nhánh `_`: guard không chứng minh mọi số đều được xử lý.

## Liên hệ

- [[Knowledge/Rust/Enum|Enum]] cung cấp các biến thể thường được match; [[Knowledge/Rust/Expression|Expression]] giúp hiểu match có thể tạo giá trị.
- Các vị trí dùng trong game được giải thích trong [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|bộ review theo task]].

## Tự kiểm tra

Thử giá trị 0 trong ví dụ cuối và theo dõi nhánh được chọn.
