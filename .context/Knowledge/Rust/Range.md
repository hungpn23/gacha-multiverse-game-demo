---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Range

**Mức độ:** Chưa đánh giá.

## Định nghĩa

Range mô tả khoảng giá trị. `a..b` gồm a và không gồm b; `a..=b` gồm cả hai đầu. Game rút `0..100` (0 đến 99) và duyệt cột nền chính `-12..=12` (25 cột); phân biệt hai dạng để tránh sai lệch một đơn vị.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`; với từng ví dụ, chép toàn bộ code vào `tmp/review-knowledge.rs`, rồi chạy `rustc --edition 2024 tmp/review-knowledge.rs -o tmp/review-knowledge && ./tmp/review-knowledge`. Mỗi ví dụ là một chương trình độc lập, giản lược từ ý tưởng trong game và không cần Bevy.

## Ví dụ 1 — Không gồm cuối

```rust
fn main() {
    for value in 0..3 { print!("{value} "); }
}
```

Kết quả dự kiến: `0 1 2`.

**Thử lỗi compiler:** Dùng `0.."3"`: hai đầu có kiểu không tương thích.

## Ví dụ 2 — Gồm cả cuối

```rust
fn main() {
    for x in -1..=1 { print!("{x} "); }
}
```

Kết quả dự kiến: `-1 0 1`.

**Thử lỗi compiler:** Dùng `-1..="1"`: số và chuỗi không cùng kiểu.

## Ví dụ 3 — Đếm cột

```rust
fn main() {
    let count = (-12..=12).count();
    println!("{count}");
}
```

Kết quả dự kiến: `25`.

**Thử lỗi compiler:** Đổi `-12` thành `"-12"`: hai đầu khoảng khác kiểu.

## Liên hệ

- [[Knowledge/Rust/for|for]] dùng range để lặp; [[Knowledge/Rust/i32|i32]] là kiểu cột trong game.
- Các vị trí dùng trong game được giải thích trong [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|bộ review theo task]].

## Tự kiểm tra

Đổi `..=` thành `..` trong ví dụ đếm và giải thích kết quả.
