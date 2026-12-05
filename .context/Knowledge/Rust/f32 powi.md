---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# f32::powi

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`value.powi(n)` nâng số `value` kiểu `f32` lên lũy thừa `n`. Số mũ của `powi` có kiểu số nguyên `i32`. Khi số mũ bằng `2`, kết quả về mặt toán học là `value × value`. Phương thức `powf` nhận số mũ kiểu `f32`, chẳng hạn `0.5`.

Game dùng `progress.powi(2)` để tính phần bình phương trong công thức làm mượt `p²(3 − 2p)`. [Tài liệu Rust về f32::powi](https://doc.rust-lang.org/std/primitive.f32.html#method.powi)

## Ví dụ — Bình phương tiến độ

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc của repo, chạy `mkdir -p tmp`, chép code vào `tmp/powi-example.rs`, rồi chạy `rustc --edition 2024 tmp/powi-example.rs -o tmp/powi-example && ./tmp/powi-example`.

```rust
fn main() {
    let progress: f32 = 0.25;
    let squared_progress = progress.powi(2);
    let smooth_progress = squared_progress * (3.0 - 2.0 * progress);

    println!("Bình phương: {squared_progress}");
    println!("Tiến độ làm mượt: {smooth_progress}");
}
```

Ví dụ giữ phép tính của game và cung cấp sẵn `0.25` thay cho việc tính thời gian. Kết quả là `0.0625` cho bình phương và `0.15625` cho tiến độ làm mượt. Ví dụ đã được biên dịch và chạy độc lập trong thư mục tạm.

## Thử lỗi biên dịch

Đổi `progress.powi(2)` thành `progress.powi(2.0)`. Compiler báo `E0308` vì số mũ phải là `i32`, còn `2.0` là số dấu phẩy động.

## Liên hệ

- [[Knowledge/Rust/f32|f32]] giải thích kiểu của `progress` và kết quả trả về.
- [[Codebase/Review theo task/05 - Nhảy theo ô và nhận lệnh liên tiếp#Tính thử một bước từ ô (0,0) lên (0,-1)|Tính thử một bước nhảy]] minh họa vị trí của nhân vật khi đưa tiến độ đã làm mượt vào phép tính.
