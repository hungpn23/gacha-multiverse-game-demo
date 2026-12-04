---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# val_num_f32

**Mức độ** — Chưa đánh giá.

## Định nghĩa

`val_num_f32()` là phương thức của `ValNum` trong Bevy UI. Các hàm như `px(20)` gọi phương thức này để đổi số đầu vào thành `f32` rồi gắn đơn vị pixel. Với `i32`, Bevy 0.20.1 triển khai trực tiếp bằng `self as f32`, nên hai cách có cùng kết quả làm tròn. Khi bật tính năng `bevy_ui`, `use bevy::prelude::*;` đưa `ValNum` vào phạm vi sử dụng. [Tài liệu Bevy 0.20.1 về ValNum](https://docs.rs/bevy/latest/bevy/ui/trait.ValNum.html)

## Ví dụ — Đổi ô lưới thành vị trí

Ví dụ mô phỏng cách đặt nhân vật trong `src/player.rs`. Cột của ô đi vào X, hàng của ô đi vào Z và độ cao Y cố định ở 0. Sau đó hai cách đổi kiểu được áp dụng cho một số đủ lớn để thấy kết quả làm tròn. Chương trình chỉ in ra terminal.

Cần Rust hỗ trợ edition 2024, Cargo và Bevy 0.20.1. Từ thư mục gốc dự án, chạy `mkdir -p tmp/val-num-example/src` và lưu cấu hình vào `tmp/val-num-example/Cargo.toml`.

```toml
[package]
name = "val-num-example"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", default-features = false, features = ["bevy_ui"] }

[profile.dev]
debug = 0
```

Chép chương trình vào `tmp/val-num-example/src/main.rs`, rồi chạy `cargo run --manifest-path tmp/val-num-example/Cargo.toml`.

```rust
use bevy::prelude::*;

fn main() {
    let column = 3_i32;
    let row = -4_i32;
    let position = Vec3::new(column.val_num_f32(), 0.0, row.val_num_f32());

    println!("Vị trí: {position:?}");

    let large_row = 16_777_217_i32;
    let by_method = large_row.val_num_f32();
    let by_cast = large_row as f32;

    println!("Phương thức: {by_method:.1}");
    println!("Ép kiểu: {by_cast:.1}");
}
```

Kết quả dự kiến

```text
Vị trí: Vec3(3.0, 0.0, -4.0)
Phương thức: 16777216.0
Ép kiểu: 16777216.0
```

**Thử lỗi compiler.** Thay `use bevy::prelude::*;` bằng `use bevy::prelude::Vec3;`. `Vec3` vẫn dùng được, còn lời gọi `.val_num_f32()` báo lỗi vì `ValNum` chưa được đưa vào phạm vi sử dụng. Với ví dụ ban đầu, việc làm tròn `16_777_217` là hành vi hợp lệ nên trình biên dịch chấp nhận.

## Kiểm tra

Đã chạy ví dụ bằng Cargo trong thư mục tạm với Bevy 0.20.1 và đối chiếu kết quả in ra. Khi chỉ import `Vec3`, trình biên dịch báo `E0599` ở các lời gọi `val_num_f32()`.

## Liên quan

- [[Knowledge/Rust/as|as]] là phép đổi kiểu mà Bevy dùng bên trong phương thức.
- [[Knowledge/Rust/Trait|Trait]] giải thích vì sao cần đưa `ValNum` vào phạm vi sử dụng.
- [[Knowledge/Bevy/Val|Val]] dùng kết quả đổi kiểu cho các giá trị bố cục như pixel.
- [[Knowledge/Bevy/Vec3|Vec3]] dùng ba số `f32` để biểu diễn vị trí trong ví dụ.
