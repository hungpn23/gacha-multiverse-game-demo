---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# const

**Mức độ:** Chưa đánh giá.

`const` khai báo hằng số có tên, kiểu được ghi rõ và giá trị được tính trong ngữ cảnh hằng số lúc biên dịch. Hằng số không phải biến mutable; không thể gán lại giá trị cho tên đó khi chương trình đang chạy. Thông thường đặt tên hằng số bằng chữ hoa và dấu gạch dưới để dễ nhận biết.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Với từng ví dụ độc lập, sao chép toàn bộ code vào `tmp/const-example.rs` và chạy lệnh bên dưới.

## Ví dụ 1 — Khai báo hằng số

```rust
const SPEED: f32 = 3.0;

fn main() {
    println!("{SPEED}");
}
```

Chạy: `rustc --edition 2024 tmp/const-example.rs -o tmp/const-example && ./tmp/const-example`. Kết quả dự kiến: `3`.

**Thử lỗi compiler:** xóa `: f32`; khai báo `const` yêu cầu ghi kiểu.

## Ví dụ 2 — Tính hằng số từ hằng số khác

```rust
const DOUBLE_SPEED: i32 = 3 * 2;

fn main() {
    println!("{DOUBLE_SPEED}");
}
```

Chạy: `rustc --edition 2024 tmp/const-example.rs -o tmp/const-example && ./tmp/const-example`. Kết quả dự kiến: `6`.

**Thử lỗi compiler:** đổi `i32` thành `bool`; giá trị số không khớp kiểu.

## Ví dụ 3 — Dùng hằng số trong phép tính

```rust
const STEP: i32 = 2;

fn main() {
    let position = 5 + STEP;
    println!("{position}");
}
```

Chạy: `rustc --edition 2024 tmp/const-example.rs -o tmp/const-example && ./tmp/const-example`. Kết quả dự kiến: `7`. Chọn sai giá trị hằng số vẫn có thể biên dịch nhưng làm hành vi lúc chạy sai ý muốn.

**Thử lỗi compiler:** thêm `STEP = 3;` trong `main`; không thể gán lại cho hằng số.

## Kiểm tra và liên hệ

Đã biên dịch và chạy ba ví dụ bằng `rustc`; kết quả đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/const-example.rs`.

- [[Knowledge/Rust/Binding|Binding]]: giải thích khai báo tên với `let`, khác với khai báo hằng số.
- [[Knowledge/Rust/f32|f32]]: một trong các kiểu có thể dùng để khai báo hằng số.
- [[Knowledge/Game-Development/Radian|Radian]]: ví dụ một hằng số góc có sẵn trong thư viện chuẩn.

## Tự kiểm tra

1. Khai báo `const` có thể bỏ kiểu không?
2. Tại sao sửa lại giá trị của `SPEED` trong lúc chương trình chạy không hợp lệ?
