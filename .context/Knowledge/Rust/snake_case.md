---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# snake_case

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`snake_case` viết các từ bằng chữ thường và nối chúng bằng dấu gạch dưới. Đây là quy ước đặt tên cho field, biến và hàm trong Rust. Tên một từ như `riding` cũng theo quy ước này. Với nhiều từ, dấu `_` giữ ranh giới giữa các từ để dễ đọc, như `grid_position` (vị trí trên lưới) và `buffered_direction` (hướng đã lưu để dùng sau) trong `src/player.rs`.

## Ví dụ độc lập

Cần `rustc` hỗ trợ edition 2024. Từ root repo, tạo thư mục `tmp/` bằng `mkdir -p tmp`, rồi chép toàn bộ ví dụ vào `tmp/snake-case.rs`. Ví dụ đọc ô của nhân vật. Cặp `(i32, i32)` thay cho `IVec2` để chương trình chạy với thư viện chuẩn.

```rust
struct Player {
    grid_position: (i32, i32),
}

fn main() {
    let player = Player { grid_position: (2, -3) };

    println!("{:?}", player.grid_position);
}
```

Chạy `rustc --edition 2024 -D non-snake-case tmp/snake-case.rs -o tmp/snake-case && ./tmp/snake-case`. Kết quả dự kiến là `(2, -3)`.

**Thử lỗi compiler.** Đổi cả ba chỗ `grid_position` thành `gridPosition` rồi chạy lại. Rust nhận ra cách đặt tên này qua kiểm tra `non_snake_case` và gợi ý `grid_position`. Mặc định kiểm tra đưa ra cảnh báo. Cờ `-D non-snake-case` yêu cầu coi cảnh báo đó là lỗi để thử riêng quy ước đặt tên.

## Liên hệ

- [[Knowledge/Rust/Struct|Struct]] giải thích vì sao field có tên và được truy cập qua tên đó.
- [[Codebase/Review theo task/04 - Tạo nhân vật và vị trí trên lưới#Dữ liệu Player và Hop|Dữ liệu Player và Hop]] cho thấy `grid_position` trong cấu trúc thật của game.
