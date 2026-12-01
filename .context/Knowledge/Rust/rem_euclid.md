---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# rem_euclid

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`rem_euclid` trả phần dư Euclid; với số chia dương, kết quả không âm. Trong game `(x+24).rem_euclid(48)-24` đưa vị trí tâm về khoảng [-24,24), kể cả khi x đi quá mép âm. Khác phép `%` của Rust, phần dư của `%` có thể âm khi số bị chia âm.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`; với từng ví dụ, chép toàn bộ code vào `tmp/review-knowledge.rs`, rồi chạy `rustc --edition 2024 tmp/review-knowledge.rs -o tmp/review-knowledge && ./tmp/review-knowledge`. Mỗi ví dụ là một chương trình độc lập, giản lược từ ý tưởng trong game và không cần Bevy.

## Ví dụ 1 — So sánh số âm

```rust
fn main() {
    println!("{} {}", (-1_i32) % 5, (-1_i32).rem_euclid(5));
}
```

Kết quả dự kiến: `-1 4`.

**Thử lỗi compiler:** Thay `5` bằng chuỗi: phép toán không nhận &str.

## Ví dụ 2 — Quay qua mép phải

```rust
fn main() {
    let x = 25_i32;
    println!("{}", (x + 24).rem_euclid(48) - 24);
}
```

Kết quả dự kiến: `-23`.

**Thử lỗi compiler:** Thay số chia `48` bằng chuỗi: không khớp kiểu số.

## Ví dụ 3 — Quay qua mép trái

```rust
fn main() {
    let x = -25_i32;
    println!("{}", (x + 24).rem_euclid(48) - 24);
}
```

Kết quả dự kiến: `23`.

**Thử lỗi compiler:** Thay `x` thành chuỗi: không thể cộng chuỗi với số.

## Liên hệ

- [[Knowledge/Rust/i32|i32]] và [[Knowledge/Rust/f32|f32]] minh họa các kiểu số được dùng.
- Các vị trí dùng trong game được giải thích trong [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|bộ review theo task]].

## Tự kiểm tra

Tính tay kết quả khi x bằng 24; giải thích vì sao đầu phải không nằm trong khoảng.
