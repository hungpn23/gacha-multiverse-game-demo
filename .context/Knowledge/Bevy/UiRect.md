---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# UiRect

**Mức độ:** Chưa đánh giá.

`UiRect` lưu bốn giá trị cho bốn cạnh, thường dùng cho margin hoặc padding của giao diện. Ví dụ, margin trái và trên âm dịch từng nét tâm ngắm lùi đi nửa kích thước để tâm nét nằm ở giữa.

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo tạo `tmp/ui-learning/src` và file `tmp/ui-learning/Cargo.toml`:

```toml
[package]
name = "ui-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }

[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

Ví dụ độc lập: chép code vào `tmp/ui-learning/src/main.rs`, rồi chạy `cargo run --manifest-path tmp/ui-learning/Cargo.toml` từ root repo. Có thể cần tải dependency. Ví dụ mô phỏng dữ liệu HUD, chỉ in kết quả và không mở cửa sổ.

## Ví dụ — Chữ điểm ở góc trên

Mô phỏng nhãn điểm đặt cách mép trên và trái 20 pixel. Kết quả dự kiến: `Score: 0; top=Px(20.0); left=Px(20.0); white=true`.

```rust
use bevy::prelude::*;

fn main() {
    let text = Text::new("Score: 0");
    let layout = Node {
        position_type: PositionType::Absolute,
        top: Val::Px(20.0),
        left: Val::Px(20.0),
        margin: UiRect::all(Val::Px(0.0)),
        ..Default::default()
    };
    let background = BackgroundColor(Color::WHITE);
    println!("{}; top={:?}; left={:?}; white={}", text.0, layout.top, layout.left, background.0 == Color::WHITE);
}
```

Chạy: `cargo run --manifest-path tmp/ui-learning/Cargo.toml`.

**Thử lỗi compiler:** Thay `UiRect::all(Val::Px(0.0))` bằng `UiRect::all(0.0)`; hàm cần `Val`. Nếu nhập sai vị trí hoặc kích thước nhưng vẫn dùng đúng kiểu, code có thể biên dịch nhưng bố cục sai; đó là kết quả hiển thị sai chứ không phải lỗi compiler.

## Liên quan

- [[Knowledge/Bevy/Text|Text]]: chứa nội dung chữ trong cùng giao diện.

- [[Knowledge/Bevy/Node|Node]]: xác định bố cục trong cùng giao diện.

- [[Knowledge/Bevy/Val|Val]]: ghi đơn vị cho kích thước và vị trí trong cùng giao diện.

- [[Knowledge/Bevy/PositionType|PositionType]]: chọn cách đặt vị trí trong cùng giao diện.

- [[Knowledge/Bevy/BackgroundColor|BackgroundColor]]: tạo màu nền cho phần tử trong cùng giao diện.

- [[Knowledge/Bevy/Query|Query]]: tìm nhãn điểm để cập nhật nội dung.
