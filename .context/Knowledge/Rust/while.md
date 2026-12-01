---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# while

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`while condition { ... }` lặp khi điều kiện còn đúng, kiểm tra lại trước mỗi vòng. Trong game, `while next_row_to_spawn >= minimum_required_row_index` sinh hàng rồi giảm next_row_to_spawn; nếu quên thay đổi điều kiện dừng, vòng lặp có thể không kết thúc khi chạy. Khác `for` duyệt trực tiếp một khoảng, while dùng một điều kiện bất kỳ.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`; với từng ví dụ, chép toàn bộ code vào `tmp/review-knowledge.rs`, rồi chạy `rustc --edition 2024 tmp/review-knowledge.rs -o tmp/review-knowledge && ./tmp/review-knowledge`. Mỗi ví dụ là một chương trình độc lập, giản lược từ ý tưởng trong game và không cần Bevy.

## Ví dụ 1 — Đếm xuống

```rust
fn main() {
    let mut row = 2;
    while row >= 0 { print!("{row} "); row -= 1; }
}
```

Kết quả dự kiến: `2 1 0`.

**Thử lỗi compiler:** Bỏ `mut` khỏi row: phép trừ gán cần thay đổi binding.

## Ví dụ 2 — Không vào vòng lặp

```rust
fn main() {
    let row = 0;
    while row < 0 { println!("unreachable"); }
    println!("done");
}
```

Kết quả dự kiến: `done`.

**Thử lỗi compiler:** Đổi điều kiện thành `while row`: số nguyên không phải bool.

## Ví dụ 3 — Thoát sớm

```rust
fn main() {
    let mut row = 3;
    while row > 0 {
        if row == 2 { break; }
        row -= 1;
    }
    println!("{row}");
}
```

Kết quả dự kiến: `2`.

**Thử lỗi compiler:** Bỏ `mut` khỏi row: không thể gán giá trị mới.

## Liên hệ

- [[Knowledge/Rust/for|for]] giúp so sánh hai dạng lặp; [[Knowledge/Rust/break|break]] có thể thoát sớm.
- Các vị trí dùng trong game được giải thích trong [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|bộ review theo task]].

## Tự kiểm tra

Đổi giới hạn dừng từ 2 thành 1 và dự đoán số được in.
