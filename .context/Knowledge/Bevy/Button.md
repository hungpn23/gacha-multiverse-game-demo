---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# Button

**Mức độ:** Chưa đánh giá.

Trong Bevy 0.20.1, `bevy::ui_widgets::Button` đánh dấu một phần tử là nút có thể tương tác. Nó xử lý trạng thái nhấn và phát tín hiệu kích hoạt khi người dùng hoàn thành thao tác bấm, nếu ứng dụng đã cài các plugin và hệ thống đầu vào liên quan. `DefaultPlugins` bao gồm plugin nút. Bản thân `Button` không tự vẽ hình hoặc tự bắt đầu trận: cần thêm bố cục, màu, chữ và xử lý khi nút được kích hoạt.

Ví dụ, có thể dùng nút **START GAME** trong menu và xử lý việc vào trận khi nút được kích hoạt. Ví dụ dưới mô phỏng dữ liệu giao diện bằng Bevy 0.20.1, không mở cửa sổ hay mô phỏng thao tác chuột.

## Chuẩn bị

Cần Rust, Cargo và dependency Bevy 0.20.1. Từ root repo, tạo `tmp/ui-learning/Cargo.toml`:

```toml
[package]
name = "ui-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Tạo thư mục `tmp/ui-learning/src/bin`. Ví dụ là một chương trình độc lập: chép code vào tên file tương ứng và chạy lệnh ghi ngay dưới ví dụ. Ví dụ này không cài plugin tương tác hay vẽ giao diện; nó chỉ kiểm tra dữ liệu nút.

## Ví dụ — Đánh dấu nút bắt đầu

Lưu vào `tmp/ui-learning/src/bin/button_01.rs`. Dự kiến in `Nút: START GAME`.

```rust
use bevy::{prelude::*, ui_widgets::Button};

fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn((Button, Text::new("START GAME")));
    let mut buttons = world.query_filtered::<&Text, With<Button>>();
    for text in buttons.iter(world) {
        println!("Nút: {}", text.0);
    }
}
```

Chạy: `cargo run --manifest-path tmp/ui-learning/Cargo.toml --bin button_01`.

**Thử lỗi compiler:** Xóa `ui_widgets::Button` khỏi dòng `use`; compiler không tìm thấy tên `Button`. Nếu chỉ xóa `Button` khỏi `spawn`, chương trình vẫn biên dịch nhưng truy vấn không tìm thấy nút: đây là kết quả sai lúc chạy.

## Liên quan

- [[Knowledge/Bevy/Node|Node]]: quy định vị trí và kích thước; `Button` không thay thế bố cục.
- [[Knowledge/Bevy/Text|Text]]: chứa chữ hiển thị trên nút.
- [[Knowledge/Bevy/BackgroundColor|BackgroundColor]]: xác định màu nền của nút.
- [[Knowledge/Bevy/Query|Query]]: giúp tìm các nút hoặc dữ liệu của chúng khi cần xử lý.
- [[Knowledge/Bevy/ButtonInput|ButtonInput]]: đọc nút bàn phím hoặc chuột; đây là khái niệm khác với nút giao diện `Button`.
