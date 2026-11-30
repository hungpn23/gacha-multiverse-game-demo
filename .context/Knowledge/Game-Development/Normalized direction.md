---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/game-development
---
# Hướng đã được chuẩn hóa

**Mức độ:** Chưa đánh giá.

Một hướng đã được chuẩn hóa là một vector khác 0 đã được thay đổi độ dài về 1 trong khi giữ nguyên hướng. Tính độ dài của vector, rồi chia từng thành phần cho độ dài đó. Với vector ba chiều `(x, y, z)`, độ dài là `sqrt(x² + y² + z²)`.

Trong game, hướng được chuẩn hóa cho biết nhân vật hoặc kẻ địch đi về đâu; quãng đường cần đi trong lượt cập nhật được tính riêng rồi nhân vào hướng đó. Nhờ vậy đi chéo không tự nhanh hơn đi thẳng. Vector `(0, 0, 0)` không có hướng và không thể chia cho độ dài 0 để tạo hướng đơn vị; game dùng `normalize_or_zero` để giữ nó bằng 0. Phép tính số thực có thể có sai số làm tròn, nên độ dài tính được thường xấp xỉ 1.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Với từng ví dụ độc lập, chép toàn bộ code vào `tmp/normalized-direction.rs`, rồi chạy `rustc --edition 2024 tmp/normalized-direction.rs -o tmp/normalized-direction && ./tmp/normalized-direction`. Ví dụ dùng Rust thuần để làm rõ phép tính; chúng giản lược code game và không mở cửa sổ.

## Ví dụ 1 — Kẻ địch tìm hướng tới nhân vật

Giả sử từ kẻ địch đến nhân vật lệch 3 đơn vị theo X, 4 đơn vị theo Z. Vector `(3, 0, 4)` dài 5; hướng chuẩn hóa là `(0.60, 0, 0.80)`.

```rust
fn main() {
    let x: f32 = 3.0;
    let z: f32 = 4.0;
    let length = (x * x + z * z).sqrt();
    let direction_x = x / length;
    let direction_z = z / length;
    println!("Hướng: ({direction_x:.2}, 0, {direction_z:.2})");
}
```

Chạy lệnh ở phần chuẩn bị. Kết quả dự kiến: `Hướng: (0.60, 0, 0.80)`.

**Thử lỗi compiler:** thay `let x: f32 = 3.0` bằng `let x: f32 = "3"`; chuỗi không khớp kiểu số. Nếu quên chia cho độ dài, code vẫn biên dịch nhưng vector còn chứa độ lớn ban đầu.

## Ví dụ 2 — Đi chéo không nhanh hơn

Giả lập đi chéo một giây với tốc độ 3 đơn vị/giây. Sau chuẩn hóa, tổng quãng đường đi chéo vẫn xấp xỉ 3.

```rust
fn main() {
    let x: f32 = 1.0;
    let z: f32 = -1.0;
    let length = (x * x + z * z).sqrt();
    let movement_distance: f32 = 3.0;
    let move_x = x / length * movement_distance;
    let move_z = z / length * movement_distance;
    let distance = (move_x * move_x + move_z * move_z).sqrt();
    println!("Quãng đường: {distance:.2}");
}
```

Chạy lệnh ở phần chuẩn bị. Kết quả dự kiến: `Quãng đường: 3.00`. Nếu bỏ bước chia cho `length`, code vẫn chạy nhưng quãng đường tăng lên khoảng 4.24.

**Thử lỗi compiler:** thay `movement_distance: f32 = 3.0` bằng `movement_distance: f32 = "3"`; phép gán sai kiểu.

## Ví dụ 3 — Không có hướng đi

Khi không bấm phím, hướng X/Z đều bằng 0. Ví dụ kiểm tra độ dài trước khi chia và giữ hai thành phần bằng 0.

```rust
fn main() {
    let x: f32 = 0.0;
    let z: f32 = 0.0;
    let length = (x * x + z * z).sqrt();
    let mut direction_x = 0.0;
    let mut direction_z = 0.0;
    if length > 0.0 {
        direction_x = x / length;
        direction_z = z / length;
    }
    println!("Hướng: ({direction_x}, 0, {direction_z})");
}
```

Chạy lệnh ở phần chuẩn bị. Kết quả dự kiến: `Hướng: (0, 0, 0)`.

**Thử lỗi compiler:** bỏ `mut` khỏi `direction_x`; code trong `if` không được gán lại biến bất biến. Với số thực, chia `0.0 / 0.0` tạo `NaN` lúc chạy; không nên khẳng định compiler sẽ bắt lỗi này.

## Liên quan

- [[Knowledge/Bevy/normalize_or_zero|normalize_or_zero]]: phương thức game dùng để chuẩn hóa hoặc giữ vector 0; bao gồm các giới hạn với số quá nhỏ hoặc không hữu hạn.
- [[Knowledge/Bevy/Vec3|Vec3]]: chứa ba thành phần X/Y/Z của hướng game.
- [[Knowledge/Bevy/Dir3|Dir3]]: kiểu hướng đã chuẩn hóa được dùng khi tạo tia bắn.
- [[Knowledge/Game-Development/3D coordinates|Tọa độ 3D]]: giúp phân biệt các trục dùng trong ví dụ.
- [[Knowledge/Bevy/Time|Time]]: cung cấp thời gian lượt cập nhật để tính quãng đường sau khi đã có hướng.

## Tự kiểm tra

1. Vector `(3, 0, 4)` dài bao nhiêu? Sau chuẩn hóa, hướng của nó có thay đổi không?
2. Vì sao không nên nhân thẳng `(1, 0, -1)` với tốc độ nếu muốn đi chéo và đi thẳng nhanh như nhau?
3. Khi không bấm phím, vì sao không thể chia vector 0 cho độ dài của nó?

Đã biên dịch và chạy ba ví dụ bằng `rustc`, kết quả đúng như dự kiến. Chưa chạy nguyên văn lệnh với tên file ở phần chuẩn bị và chưa thử các biến thể gây lỗi compiler.
