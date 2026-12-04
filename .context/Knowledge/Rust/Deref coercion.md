---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
  - topic/ownership
---
# Deref coercion

**Mức độ** — Chưa đánh giá.

## Định nghĩa

Deref coercion là việc Rust đổi kiểu tham chiếu ngầm ở nơi đã có kiểu đích cụ thể, chẳng hạn đối số của một hàm. Khi `W` triển khai `Deref<Target = T>`, Rust có thể dùng `&W` ở nơi cần `&T`. Với `DerefMut`, Rust có thể dùng `&mut W` ở nơi cần `&mut T`.

Ở `apply_matte_material(&mut materials, ...)` trong `src/player.rs`, tham số khai báo `&mut Assets<StandardMaterial>`. Rust đi từ `&mut ResMut<Assets<StandardMaterial>>` tới tham chiếu mà chữ ký yêu cầu. Cơ chế tự tìm phương thức khi viết `value.method()` được dùng để tìm receiver của lời gọi. Deref coercion ở đối số dựa vào kiểu tham số đã biết.

## Ví dụ độc lập

Thay kho tài nguyên bằng số nguyên và thay `ResMut` bằng `Box` để quan sát cách kiểu đối số thay đổi trong Rust thuần.

Cần `rustc` hỗ trợ edition 2024. Từ root dự án, tạo `tmp/` nếu cần và lưu code vào `tmp/deref-coercion.rs`.

```rust
fn set_default(value: &mut i32) {
    *value = 0;
}

fn read(value: &i32) -> i32 {
    *value
}

fn main() {
    let mut value = Box::new(7_i32);

    println!("{}", read(&value));
    set_default(&mut value);
    println!("{}", read(&value));
}
```

Chạy `rustc --edition 2024 tmp/deref-coercion.rs -o tmp/deref-coercion && ./tmp/deref-coercion`. Kết quả lần lượt là `7` và `0`.

**Thử lỗi biên dịch.** Đổi thành `set_default(&value)`. Compiler báo `E0308` vì tham chiếu chỉ đọc không cung cấp quyền sửa.

## Liên hệ

- [[Knowledge/Rust/Deref trait|Deref trait]] là cơ sở để Rust tìm kiểu đích của tham chiếu chỉ đọc.
- [[Knowledge/Rust/DerefMut|DerefMut]] cho phép coercion sang tham chiếu có thể sửa.
- [[Knowledge/Bevy/ResMut|ResMut]] cung cấp ví dụ áp dụng trong `spawn_player`.

[Rust Reference về type coercions](https://doc.rust-lang.org/reference/type-coercions.html)
