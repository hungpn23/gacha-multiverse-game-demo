---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
  - topic/ownership
---
# Arc

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`Arc<T>` cho phép nhiều giá trị cùng sở hữu một dữ liệu kiểu `T`. `Arc::new(value)` cấp phát vùng nhớ chứa dữ liệu và tạo chủ sở hữu đầu tiên. `Arc::clone(&value)` tạo thêm một chủ sở hữu trỏ vào cùng vùng nhớ và tăng bộ đếm chủ sở hữu bằng một thao tác an toàn giữa các luồng. Số thao tác của lần clone không phụ thuộc kích thước của `T`. Khi chủ sở hữu cuối cùng bị hủy, dữ liệu bên trong được hủy.

Trong Bevy 0.20.1, `Assets::add` trả về `Handle::Strong` chứa `Arc<StrongHandle>`. Trong `spawn_player_body` ở `src/player.rs`, clone handle tăng số chủ sở hữu của thông tin dùng để giữ tài nguyên. Dữ liệu hình học và vật liệu vẫn nằm trong kho chung của Bevy.

## Ví dụ chạy độc lập

Ví dụ mô phỏng phần thân và đầu nhân vật dùng chung một màu. Mảng ba số đóng vai trò dữ liệu dùng chung để thấy cách đếm chủ sở hữu. Trong game, Bevy dùng `Arc` cho thông tin của handle và lưu màu bên trong vật liệu ở kho tài nguyên.

Cần `rustc` hỗ trợ edition 2024. Từ root repo, lưu code vào `tmp/arc.rs` (tạo `tmp/` bằng `mkdir -p tmp` nếu cần). Chạy `rustc --edition 2024 tmp/arc.rs -o tmp/arc-demo && ./tmp/arc-demo`. Ví dụ chỉ dùng thư viện chuẩn.

```rust
use std::sync::Arc;

fn main() {
    let body_color = Arc::new([0.95_f32, 0.95, 0.91]);

    println!("Chủ sở hữu ban đầu = {}", Arc::strong_count(&body_color));

    let head_color = Arc::clone(&body_color);

    assert!(Arc::ptr_eq(&body_color, &head_color));
    println!("Sau clone = {}", Arc::strong_count(&head_color));
    drop(body_color);
    println!("Sau khi thả màu thân = {}", Arc::strong_count(&head_color));
    println!("Màu đầu vẫn đọc được = {:?}", *head_color);
}
```

Kết quả dự kiến là bộ đếm lần lượt bằng `1`, `2`, `1`. `Arc::ptr_eq` kiểm tra hai chủ sở hữu trỏ vào cùng vùng nhớ. Sau khi thả `body_color`, `head_color` vẫn đọc được `[0.95, 0.95, 0.91]`.

## Thử lỗi biên dịch

Thay `let head_color = Arc::clone(&body_color);` bằng `let head_color = body_color;`. Compiler báo `E0382` ở lần dùng lại `body_color` trong `assert!`. Phép gán đã chuyển chủ sở hữu sang `head_color`. Muốn cả hai tên tiếp tục dùng được thì tạo thêm một chủ sở hữu bằng `Arc::clone`.

## Liên quan

- [[Knowledge/Rust/Clone|Clone]] giải thích vì sao chi phí sao chép phụ thuộc kiểu dữ liệu.
- [[Knowledge/Rust/Move|Move]] giải thích vì sao chuyển một giá trị `Arc` không làm tăng số chủ sở hữu.
- [[Knowledge/Bevy/Handle|Handle]] mô tả cách các phần của nhân vật giữ cùng tài nguyên trong Bevy.

Nguồn đọc thêm [Tài liệu thư viện chuẩn Rust về Arc](https://doc.rust-lang.org/std/sync/struct.Arc.html).
