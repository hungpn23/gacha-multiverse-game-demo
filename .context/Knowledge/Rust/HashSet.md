---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# HashSet

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`HashSet<T>` là tập phần tử duy nhất, hỗ trợ thêm, kiểm tra thành viên và xóa. Game lưu ô có cây/đá trong `HashSet<IVec3>`, dùng [[Knowledge/Bevy/IVec3|tọa độ nguyên X/Y/Z]] làm khóa cho mỗi ô. Dựng hình cây hoặc đá và đánh dấu ô bị chặn là hai thao tác riêng. Thứ tự duyệt của HashSet có thể khác thứ tự các ô trên bản đồ.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`; với từng ví dụ, chép toàn bộ code vào `tmp/review-knowledge.rs`, rồi chạy `rustc --edition 2024 tmp/review-knowledge.rs -o tmp/review-knowledge && ./tmp/review-knowledge`. Mỗi ví dụ là một chương trình độc lập, giản lược từ ý tưởng trong game và không cần Bevy.

## Ví dụ 1 — Thêm và tìm ô

```rust
use std::collections::HashSet;
fn main() {
    let mut blocked = HashSet::new();
    blocked.insert((1, -4));
    println!("{}", blocked.contains(&(1, -4)));
}
```

Kết quả dự kiến: `true`.

**Thử lỗi compiler:** Bỏ `mut`: không thể thêm vào tập bất biến.

## Ví dụ 2 — Không lặp phần tử

```rust
use std::collections::HashSet;
fn main() {
    let mut cells = HashSet::new();
    cells.insert(3);
    cells.insert(3);
    println!("{}", cells.len());
}
```

Kết quả dự kiến: `1`.

**Thử lỗi compiler:** Thêm `cells.insert("3")`: chuỗi không khớp kiểu số của tập.

## Ví dụ 3 — Dọn ô một hàng

```rust
use std::collections::HashSet;
fn main() {
    let mut cells = HashSet::from([(1, -4), (2, -5)]);
    cells.retain(|cell| cell.1 != -4);
    println!("{}", cells.len());
}
```

Kết quả dự kiến: `1`.

**Thử lỗi compiler:** Đổi `cell.1` thành `cell.2`: tuple hai phần tử không có trường số 2.

## Liên hệ

- [[Knowledge/Rust/Tuple|Tuple]] có thể biểu diễn tọa độ hai số trong ví dụ giản lược.
- Các vị trí dùng trong game được giải thích trong [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|bộ review theo task]].

## Tự kiểm tra

Thêm một ô cùng hàng -4 và dự đoán số ô còn lại sau retain.
