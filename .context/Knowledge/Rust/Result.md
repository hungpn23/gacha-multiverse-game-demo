---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Result

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`Result<T, E>` biểu diễn thành công `Ok(T)` hoặc lỗi `Err(E)`. Khác `Option`, nhánh lỗi có thông tin lỗi. Game dùng kết quả đọc file, parse số và đổi tọa độ để chọn nhánh xử lý rõ ràng.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`; với từng ví dụ, chép toàn bộ code vào `tmp/review-knowledge.rs`, rồi chạy `rustc --edition 2024 tmp/review-knowledge.rs -o tmp/review-knowledge && ./tmp/review-knowledge`. Mỗi ví dụ là một chương trình độc lập, giản lược từ ý tưởng trong game và không cần Bevy.

## Ví dụ 1 — Parse thành công

```rust
fn main() {
    let value = "12".parse::<u32>();
    println!("{value:?}");
}
```

Kết quả dự kiến: `Ok(12)`.

**Thử lỗi compiler:** Thay `u32` bằng tên kiểu không tồn tại để compiler báo không tìm thấy kiểu.

## Ví dụ 2 — Tự xử lý lỗi parse

```rust
fn main() {
    let value = "sai".parse::<u32>();
    match value {
        Ok(n) => println!("{n}"),
        Err(_) => println!("khong doc duoc"),
    }
}
```

Kết quả dự kiến: `khong doc duoc`.

**Thử lỗi compiler:** Xóa nhánh `Err(_)`: match chưa bao phủ mọi trường hợp.

## Ví dụ 3 — Trả kết quả từ hàm

```rust
fn divide(a: i32, b: i32) -> Result<i32, &'static str> {
    if b == 0 { return Err("chia cho 0"); }
    Ok(a / b)
}
fn main() { println!("{:?}", divide(8, 2)); }
```

Kết quả dự kiến: `Ok(4)`.

**Thử lỗi compiler:** Đổi `Ok(a / b)` thành `Ok("bon")`: kiểu thành công không phải i32.

## Liên hệ

- [[Knowledge/Rust/Enum|Enum]] mô tả biến thể; [[Knowledge/Rust/String|String]] liên quan khi đọc và parse văn bản.
- Các vị trí dùng trong game được giải thích trong [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|bộ review theo task]].

## Tự kiểm tra

Thử `divide(8, 0)` và giải thích nhánh trả về.
