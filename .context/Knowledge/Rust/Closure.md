---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Closure

**Mức độ:** Chưa đánh giá.

## Định nghĩa

Closure là hàm nhỏ có thể dùng biến ở phạm vi bao quanh. Cú pháp `|tham_so| biểu_thức` tạo closure; khác một hàm thông thường ở chỗ có thể nắm bắt môi trường. Game dùng `retain(|cell| cell.y != lane.row_index)` để chỉ giữ ô không thuộc hàng đang dọn.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`; với từng ví dụ, chép toàn bộ code vào `tmp/review-knowledge.rs`, rồi chạy `rustc --edition 2024 tmp/review-knowledge.rs -o tmp/review-knowledge && ./tmp/review-knowledge`. Mỗi ví dụ là một chương trình độc lập, giản lược từ ý tưởng trong game và không cần Bevy.

## Ví dụ 1 — Tính với tham số

```rust
fn main() {
    let double = |x: i32| x * 2;
    println!("{}", double(3));
}
```

Kết quả dự kiến: `6`.

**Thử lỗi compiler:** Gọi `double("3")`: tham số yêu cầu i32.

## Ví dụ 2 — Đọc biến bên ngoài

```rust
fn main() {
    let row = -4;
    let same_row = |other| other == row;
    println!("{}", same_row(-4));
}
```

Kết quả dự kiến: `true`.

**Thử lỗi compiler:** Dùng `same_row("-4")`: chuỗi không so sánh bằng i32.

## Ví dụ 3 — Giữ phần tử phù hợp

```rust
fn main() {
    let mut rows = vec![-4, -5];
    let remove_row = -4;
    rows.retain(|row| *row != remove_row);
    println!("{rows:?}");
}
```

Kết quả dự kiến: `[-5]`.

**Thử lỗi compiler:** Bỏ dấu `*` trước `row`: so sánh reference với số không cùng kiểu trong biểu thức này.

## Liên hệ

- [[Knowledge/Rust/Function|Function]] là nền để so sánh; [[Knowledge/Rust/Borrowing|Borrowing]] giải thích quyền truy cập dữ liệu.
- Các vị trí dùng trong game được giải thích trong [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|bộ review theo task]].

## Tự kiểm tra

Đổi hàng cần xóa thành -5 rồi dự đoán vector còn lại.
