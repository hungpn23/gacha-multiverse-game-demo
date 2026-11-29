---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# usize

**Mức độ:** Chưa đánh giá.

`usize` là kiểu số nguyên không âm có số bit phụ thuộc kiến trúc máy, đủ để biểu diễn kích thước và chỉ số bộ nhớ theo kiến trúc đó. Rust thường dùng nó cho kích thước tập hợp và chỉ số mảng. Trong game, giới hạn số kẻ địch và biến đếm hiện dùng `usize`.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Với từng ví dụ độc lập, chép code vào `tmp/usize-example.rs`, rồi chạy `rustc --edition 2024 tmp/usize-example.rs -o tmp/usize-example && ./tmp/usize-example`. Ví dụ chỉ in dữ liệu, không cần Bevy.

## Ví dụ 1 — Giới hạn số kẻ địch

So sánh số kẻ địch với giới hạn 5. Kết quả dự kiến: `Đã đủ: false`.

```rust
fn main() {
    let max_enemies: usize = 5;
    let enemy_count: usize = 3;
    println!("Đã đủ: {}", enemy_count >= max_enemies);
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** đổi `max_enemies` thành `-1`; `usize` không biểu diễn số âm.

## Ví dụ 2 — Chọn vị trí theo chỉ số

Ví dụ giản lược danh sách vị trí sinh; kết quả dự kiến `Vị trí: 2`.

```rust
fn main() {
    let spawn_positions = [1, 2, 3];
    let position_index: usize = 1;
    println!("Vị trí: {}", spawn_positions[position_index]);
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** đổi `position_index` thành `u64`; chỉ số mảng trong trường hợp này cần `usize`. Chỉ số đúng kiểu nhưng vượt phạm vi có thể gây lỗi compiler hoặc panic lúc chạy tùy trường hợp; đúng kiểu không bảo đảm giá trị hợp lệ.

## Ví dụ 3 — Đếm kẻ địch

Giả lập đếm ba kẻ địch; kết quả dự kiến `Số kẻ địch: 3`.

```rust
fn main() {
    let enemies = [1, 1, 1];
    let mut enemy_count: usize = 0;
    for _ in enemies {
        enemy_count += 1;
    }
    println!("Số kẻ địch: {enemy_count}");
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** bỏ `mut` khỏi `enemy_count`; không thể gán lại biến bất biến.

## Liên quan

- [[Knowledge/Rust/Array|Array]]: dùng `usize` khi truy cập phần tử bằng chỉ số.
- [[Knowledge/Rust/i32|i32]]: số nguyên có dấu, khác về phạm vi và không tự biến thành `usize` trong mọi phép toán.
- [[Knowledge/Rust/for|for]]: game dùng vòng lặp để đếm các kẻ địch hiện có.

## Tự kiểm tra

1. Vì sao `-1` không phải giá trị hợp lệ của `usize`?
2. Số bit của `usize` có luôn cố định như `i32` không?
3. Chỉ số có kiểu `usize` đã bảo đảm nằm trong mảng chưa?

Đã biên dịch và chạy ba ví dụ, kết quả đúng như dự kiến. Chưa thử các biến thể gây lỗi compiler hoặc panic.
