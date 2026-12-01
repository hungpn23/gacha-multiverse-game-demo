---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# if let

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`if let PATTERN = value` chạy nhánh khi giá trị khớp pattern và gắn dữ liệu bên trong vào binding. Dùng khi chỉ cần xử lý một trường hợp; khác `match` là không bắt buộc nêu hết mọi biến thể, còn `let else` đưa trường hợp không khớp sang nhánh phải thoát. Game dùng để kiểm tra có hướng, có gỗ hoặc projection đúng loại.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`; với từng ví dụ, chép toàn bộ code vào `tmp/review-knowledge.rs`, rồi chạy `rustc --edition 2024 tmp/review-knowledge.rs -o tmp/review-knowledge && ./tmp/review-knowledge`. Mỗi ví dụ là một chương trình độc lập, giản lược từ ý tưởng trong game và không cần Bevy.

## Ví dụ 1 — Có lệnh

```rust
fn main() {
    let direction = Some(1);
    if let Some(value) = direction { println!("{value}"); }
}
```

Kết quả dự kiến: `1`.

**Thử lỗi compiler:** Đổi `Some(value)` thành `Ok(value)`: Option và Result khác kiểu.

## Ví dụ 2 — Không có lệnh

```rust
fn main() {
    let direction: Option<i32> = None;
    if let Some(value) = direction { println!("{value}"); }
    else { println!("none"); }
}
```

Kết quả dự kiến: `none`.

**Thử lỗi compiler:** Đổi `direction` thành `Option<&str>` rồi gán `Some(1)`: không khớp kiểu.

## Ví dụ 3 — Kết hợp hai điều kiện

```rust
fn main() {
    let ready = true;
    let command = Some(2);
    if ready && let Some(value) = command { println!("{value}"); }
}
```

Kết quả dự kiến: `2`.

**Thử lỗi compiler:** Đổi `ready` thành `1`: toán tử && yêu cầu điều kiện bool.

## Liên hệ

- [[Knowledge/Rust/if|if]] là điều kiện thường; [[Knowledge/Rust/Enum|Enum]] giải thích biến thể.
- Các vị trí dùng trong game được giải thích trong [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|bộ review theo task]].

## Tự kiểm tra

Đổi ready thành false và giải thích vì sao thân if không chạy.
