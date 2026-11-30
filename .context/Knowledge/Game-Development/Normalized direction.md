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

Ví dụ, hướng được chuẩn hóa cho biết nhân vật hoặc kẻ địch đi về đâu; quãng đường cần đi trong lượt cập nhật được tính riêng rồi nhân vào hướng đó. Nhờ vậy đi chéo không tự nhanh hơn đi thẳng. Vector `(0, 0, 0)` không có hướng và không thể chia cho độ dài 0 để tạo hướng đơn vị; có thể dùng `normalize_or_zero` để giữ nó bằng 0. Phép tính số thực có thể có sai số làm tròn, nên độ dài tính được thường xấp xỉ 1.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Với ví dụ độc lập, chép toàn bộ code vào `tmp/normalized-direction.rs`, rồi chạy `rustc --edition 2024 tmp/normalized-direction.rs -o tmp/normalized-direction && ./tmp/normalized-direction`. Ví dụ dùng Rust thuần để làm rõ phép tính; ví dụ giản lược code game và không mở cửa sổ.

## Ví dụ — Kẻ địch tìm hướng tới nhân vật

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

## Liên quan

- [[Knowledge/Bevy/normalize_or_zero|normalize_or_zero]]: phương thức có thể dùng để chuẩn hóa hoặc giữ vector 0; bao gồm các giới hạn với số quá nhỏ hoặc không hữu hạn.
- [[Knowledge/Bevy/Vec3|Vec3]]: chứa ba thành phần X/Y/Z của hướng game.
- [[Knowledge/Bevy/Dir3|Dir3]]: kiểu hướng đã chuẩn hóa được dùng khi tạo tia bắn.
- [[Knowledge/Game-Development/3D coordinates|Tọa độ 3D]]: giúp phân biệt các trục dùng trong ví dụ.
- [[Knowledge/Bevy/Time|Time]]: cung cấp thời gian lượt cập nhật để tính quãng đường sau khi đã có hướng.
