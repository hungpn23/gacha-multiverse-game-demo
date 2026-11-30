---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
# Tọa độ 3D

**Mức độ:** Chưa đánh giá.

Tọa độ 3D mô tả vị trí bằng ba số `(x, y, z)` so với một điểm gốc. Với camera mặc định nhìn theo hướng Z âm: X dương sang phải, Y dương lên trên và Z dương hướng về phía camera. Đổi góc camera có thể làm trái, phải, gần, xa trên màn hình thay đổi; các trục trong cảnh không tự xoay theo camera.

Đối tượng có thể dùng tọa độ tương đối với đối tượng cha; ví dụ dưới đây mô tả một hệ tọa độ chung đơn giản. Các số là đơn vị khoảng cách trong cảnh, không mặc định là pixel hay mét. Với kích thước hình hộp, ba số là độ rộng, cao, sâu, chứ không phải vị trí.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Ví dụ là chương trình Rust thuần độc lập; sao chép toàn bộ vào `tmp/coordinates.rs`, rồi chạy lệnh dưới ví dụ. Chương trình chỉ in kết quả, không vẽ cảnh.

## Ví dụ — Xác định vị trí

```rust
fn main() {
    let x = -1.5;
    let y = 0.5;
    let z = 0.0;
    println!("({x}, {y}, {z})");
}
```

Chạy: `rustc --edition 2024 tmp/coordinates.rs -o tmp/coordinates && ./tmp/coordinates`.

Kết quả: `(-1.5, 0.5, 0)`. Điểm nằm bên trái gốc và cao hơn gốc.

**Thử lỗi compiler:** xóa khai báo `x`; chương trình không tìm thấy tên `x` khi in.

## Kiểm tra

ví dụ đã biên dịch và chạy bằng `rustc` trên máy hiện tại. Lệnh với đường dẫn `tmp/coordinates.rs` chưa được chạy nguyên văn. Quy ước hướng camera được đối chiếu mã Bevy 0.20.1; ví dụ không kiểm tra hình ảnh.

## Liên hệ

- [[Knowledge/Bevy/Transform|Transform]]: vị trí, hướng và tỉ lệ của một đối tượng; cần hiểu tọa độ để đọc vị trí.
- [[Knowledge/Bevy/Cuboid|Cuboid]]: ba kích thước của hình hộp dùng cùng các trục, nhưng không phải tọa độ vị trí.
- [[Knowledge/Bevy/Camera3d|Camera3d]]: xác định góc nhìn; vị trí của camera ảnh hưởng cách cảnh xuất hiện.
