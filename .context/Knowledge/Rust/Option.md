---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Option

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`Option<T>` biểu diễn một giá trị có thể có (`Some(value)`) hoặc không có (`None`); `T` là kiểu của giá trị khi có. Khác `Result<T, E>`, `Option` không chứa chi tiết vì sao thiếu. Trong game `Player.hop` và `Player.riding` dùng Option để thể hiện chưa nhảy/chưa đứng trên gỗ; `take()` lấy giá trị và để lại `None`.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`; với từng ví dụ, chép toàn bộ code vào `tmp/review-knowledge.rs`, rồi chạy `rustc --edition 2024 tmp/review-knowledge.rs -o tmp/review-knowledge && ./tmp/review-knowledge`. Mỗi ví dụ là một chương trình độc lập, giản lược từ ý tưởng trong game và không cần Bevy.

## Ví dụ 1 — Không có gỗ

```rust
fn main() {
    let riding: Option<i32> = None;
    println!("{riding:?}");
}
```

Kết quả dự kiến: `None`.

**Thử lỗi compiler:** Thay `None` bằng `Some("go")`: chuỗi không khớp `i32`.

## Ví dụ 2 — Có ô đích

```rust
fn main() {
    let destination = Some(4);
    if let Some(row) = destination { println!("{row}"); }
}
```

Kết quả dự kiến: `4`.

**Thử lỗi compiler:** Khai báo `destination: Option<i32>` rồi dùng `Some("4")`: sai kiểu.

## Ví dụ 3 — Lấy lệnh đệm

```rust
fn main() {
    let mut buffered = Some(1);
    let command = buffered.take();
    println!("{command:?} {buffered:?}");
}
```

Kết quả dự kiến: `Some(1) None`.

**Thử lỗi compiler:** Bỏ `mut`: không thể gọi phương thức cần sửa `buffered`.

## Liên hệ

- [[Knowledge/Rust/Enum|Enum]] giải thích các biến thể; [[Knowledge/Rust/Generic|Generic]] giải thích tham số kiểu T.
- Các vị trí dùng trong game được giải thích trong [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|bộ review theo task]].

## Tự kiểm tra

Tự đổi lệnh đệm sang `None` và dự đoán kết quả `take()`.
