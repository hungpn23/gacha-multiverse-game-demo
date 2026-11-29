---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/game-development
---
# Radian

**Mức độ:** Chưa đánh giá.

Radian là đơn vị đo góc. Một vòng tròn là `2π` radian = 360°, nửa vòng là `π` radian = 180°, và một phần tư vòng là `π / 2` radian = 90°. Đổi radian sang độ bằng cách nhân `180 / π`. Số biểu diễn gần đúng do giới hạn độ chính xác.

Trong Bevy, các phép quay dùng góc tính bằng radian. `FRAC_PI_2` là hằng số `π / 2` trong thư viện chuẩn Rust, tức khoảng 1,5708 radian hay 90°.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Với từng ví dụ độc lập, chép code vào `tmp/radian-example.rs` rồi chạy lệnh ngay bên dưới. Các ví dụ chỉ in kết quả, không cần Bevy.

## Ví dụ 1 — Một phần tư vòng

```rust
use std::f32::consts::FRAC_PI_2;

fn main() {
    let angle = FRAC_PI_2;
    println!("{angle:.4}");
}
```

Chạy: `rustc --edition 2024 tmp/radian-example.rs -o tmp/radian-example && ./tmp/radian-example`. Kết quả dự kiến: `1.5708`.

**Thử lỗi compiler:** đổi `FRAC_PI_2` thành `FRAC_PI_UNKNOWN`; compiler không tìm thấy hằng số.

## Ví dụ 2 — Đổi sang độ

```rust
use std::f32::consts::FRAC_PI_2;

fn main() {
    let degrees = FRAC_PI_2.to_degrees();
    println!("{degrees:.1}");
}
```

Chạy: `rustc --edition 2024 tmp/radian-example.rs -o tmp/radian-example && ./tmp/radian-example`. Kết quả dự kiến: `90.0`.

**Thử lỗi compiler:** thay hằng số bằng `"1.57"`; chuỗi không có phương thức chuyển góc như số.

## Ví dụ 3 — Gần 90°

```rust
use std::f32::consts::FRAC_PI_2;

fn main() {
    let limit = FRAC_PI_2 - 0.01;
    let degrees = limit.to_degrees();
    println!("{degrees:.2}");
}
```

Chạy: `rustc --edition 2024 tmp/radian-example.rs -o tmp/radian-example && ./tmp/radian-example`. Kết quả dự kiến: khoảng `89.43`. Dùng số radian khi người lập trình nghĩ là độ có thể tạo góc sai lúc chạy; compiler không biết ý nghĩa đơn vị để phát hiện lỗi đó.

**Thử lỗi compiler:** thay `0.01` bằng `"0.01"`; không thể trừ chuỗi khỏi số.

## Kiểm tra và liên hệ

Đã biên dịch và chạy ba ví dụ bằng `rustc`; kết quả đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/radian-example.rs`.

- [[Knowledge/Bevy/Transform|Transform]]: góc radian được dùng khi thay đổi hướng của đối tượng.
- [[Knowledge/Game-Development/Rotation axes|Trục quay]]: giải thích trục quay trong hệ tọa độ của cảnh và của vật.
- [[Knowledge/Rust/f32|f32]]: cách lưu số góc trong các ví dụ.

## Tự kiểm tra

1. `π / 2` radian bằng bao nhiêu độ?
2. Vì sao `FRAC_PI_2 - 0.01` nhỏ hơn 90°?
