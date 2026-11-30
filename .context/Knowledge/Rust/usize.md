---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# usize

**Mức độ:** Chưa đánh giá.

`usize` là kiểu số nguyên không âm có số bit phụ thuộc kiến trúc máy, đủ để biểu diễn kích thước và chỉ số bộ nhớ theo kiến trúc đó. Rust thường dùng nó cho kích thước tập hợp và chỉ số mảng. Ví dụ, giới hạn số kẻ địch và biến đếm có thể dùng `usize`.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Với ví dụ độc lập, chép code vào `tmp/usize-example.rs`, rồi chạy `rustc --edition 2024 tmp/usize-example.rs -o tmp/usize-example && ./tmp/usize-example`. Ví dụ chỉ in dữ liệu, không cần Bevy.

## Ví dụ — Giới hạn số kẻ địch

So sánh số kẻ địch với giới hạn 5. Kết quả dự kiến: `Đã đủ: false`.

```rust
fn main() {
    let max_enemies: usize = 5;
    let enemy_count: usize = 3;
    println!("Đã đủ: {}", enemy_count >= max_enemies);
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** đổi `max_enemies` thành `-1`; `usize` không biểu diễn số âm.

## Liên quan

- [[Knowledge/Rust/Array|Array]]: dùng `usize` khi truy cập phần tử bằng chỉ số.
- [[Knowledge/Rust/i32|i32]]: số nguyên có dấu, khác về phạm vi và không tự biến thành `usize` trong mọi phép toán.
- [[Knowledge/Rust/for|for]]: có thể dùng vòng lặp để đếm các kẻ địch hiện có.
