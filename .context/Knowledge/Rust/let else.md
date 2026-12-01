---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# let else

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`let PATTERN = giá_trị else { ... };` bóc dữ liệu khi pattern khớp; nhánh else phải thoát khỏi luồng hiện tại, ví dụ `return`. Khác `if let`, các binding của pattern tiếp tục dùng được sau câu lệnh. Game dùng cách này khi không lấy được viewport hoặc không có Hop.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`; với từng ví dụ, chép toàn bộ code vào `tmp/review-knowledge.rs`, rồi chạy `rustc --edition 2024 tmp/review-knowledge.rs -o tmp/review-knowledge && ./tmp/review-knowledge`. Mỗi ví dụ là một chương trình độc lập, giản lược từ ý tưởng trong game và không cần Bevy.

## Ví dụ 1 — Có giá trị

```rust
fn show(value: Option<i32>) {
    let Some(row) = value else { return };
    println!("{row}");
}
fn main() { show(Some(3)); }
```

Kết quả dự kiến: `3`.

**Thử lỗi compiler:** Đổi `return` thành `0`: nhánh else không phân kỳ và còn sai kiểu.

## Ví dụ 2 — Không có giá trị

```rust
fn read(value: Option<i32>) -> i32 {
    let Some(row) = value else { return -1 };
    row
}
fn main() { println!("{}", read(None)); }
```

Kết quả dự kiến: `-1`.

**Thử lỗi compiler:** Đổi `return -1` thành `return "none"`: kiểu trả về không khớp i32.

## Ví dụ 3 — Bóc kết quả

```rust
fn read(text: &str) -> i32 {
    let Ok(value) = text.parse::<i32>() else { return 0 };
    value
}
fn main() { println!("{}", read("8")); }
```

Kết quả dự kiến: `8`.

**Thử lỗi compiler:** Đổi pattern `Ok(value)` thành `Some(value)`: Result và Option khác kiểu.

## Liên hệ

- [[Knowledge/Rust/Binding|Binding]] giải thích biến được khai báo; [[Knowledge/Rust/Return|Return]] giải thích thoát hàm.
- Các vị trí dùng trong game được giải thích trong [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|bộ review theo task]].

## Tự kiểm tra

Đổi đầu vào cuối thành chuỗi không phải số rồi giải thích nhánh else.
