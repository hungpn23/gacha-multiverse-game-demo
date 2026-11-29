---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# UiRect

**Mức độ:** Chưa đánh giá.

`UiRect` lưu bốn giá trị cho bốn cạnh, thường dùng cho margin hoặc padding của giao diện. Trong game, margin trái và trên âm dịch từng nét tâm ngắm lùi đi nửa kích thước để tâm nét nằm ở giữa.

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

Mỗi ví dụ độc lập: chép code vào `tmp/ui-learning/src/main.rs`, rồi chạy `cargo run --manifest-path tmp/ui-learning/Cargo.toml` từ root repo. Có thể cần tải dependency. Ví dụ mô phỏng dữ liệu HUD, chỉ in kết quả và không mở cửa sổ.

## Ví dụ 1 — Chữ điểm ở góc trên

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

## Ví dụ 2 — Nét tâm ngắm tại giữa màn hình

Mô phỏng một nét ngang rộng 16 pixel, neo tại 50% và lùi trái 8 pixel. Kết quả dự kiến: `width=Px(16.0); left=Percent(50.0); margin=Px(-8.0); white=true`.

```rust
use bevy::prelude::*;

fn main() {
    let text = Text::new("+");
    let layout = Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(50.0),
        top: Val::Percent(50.0),
        width: Val::Px(16.0),
        height: Val::Px(2.0),
        margin: UiRect { left: Val::Px(-8.0), ..Default::default() },
        ..Default::default()
    };
    let background = BackgroundColor(Color::WHITE);
    println!("width={:?}; left={:?}; margin={:?}; white={}", layout.width, layout.left, layout.margin.left, background.0 == Color::WHITE);
    let _ = text;
}
```

Chạy: `cargo run --manifest-path tmp/ui-learning/Cargo.toml`.

**Thử lỗi compiler:** Đổi `left: Val::Px(-8.0)` trong `UiRect` thành `left: "-8"`; trường cần `Val`. Nếu nhập sai vị trí hoặc kích thước nhưng vẫn dùng đúng kiểu, code có thể biên dịch nhưng bố cục sai; đó là kết quả hiển thị sai chứ không phải lỗi compiler.

## Ví dụ 3 — Cập nhật nhãn điểm

Mô phỏng nhãn từ `Score: 0` thành `Score: 1`; kết quả dự kiến `Score: 1`. Chương trình chỉ in dữ liệu, chưa vẽ giao diện.

```rust
use bevy::prelude::*;

#[derive(Component)]
struct ScoreLabel;

fn update_label(mut labels: Query<&mut Text, With<ScoreLabel>>) {
    for mut text in &mut labels {
        text.0 = "Score: 1".to_string();
    }
}

fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn((
        ScoreLabel,
        Text::new("Score: 0"),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(20.0),
            margin: UiRect::all(Val::Px(0.0)),
            ..Default::default()
        },
        BackgroundColor(Color::WHITE),
    ));
    app.add_systems(Update, update_label);
    app.update();
    let world = app.world_mut();
    let mut labels = world.query::<&Text>();
    for text in labels.iter(world) {
        println!("{}", text.0);
    }
}
```

Chạy: `cargo run --manifest-path tmp/ui-learning/Cargo.toml`.

**Thử lỗi compiler:** Đổi `margin: UiRect::all(Val::Px(0.0))` thành `margin: Val::Px(0.0)`; trường margin cần `UiRect`. Nếu nhập sai vị trí hoặc kích thước nhưng vẫn dùng đúng kiểu, code có thể biên dịch nhưng bố cục sai; đó là kết quả hiển thị sai chứ không phải lỗi compiler.

## Liên quan

- [[Knowledge/Bevy/Text|Text]]: chứa nội dung chữ trong cùng giao diện.

- [[Knowledge/Bevy/Node|Node]]: xác định bố cục trong cùng giao diện.

- [[Knowledge/Bevy/Val|Val]]: ghi đơn vị cho kích thước và vị trí trong cùng giao diện.

- [[Knowledge/Bevy/PositionType|PositionType]]: chọn cách đặt vị trí trong cùng giao diện.

- [[Knowledge/Bevy/BackgroundColor|BackgroundColor]]: tạo màu nền cho phần tử trong cùng giao diện.

- [[Knowledge/Bevy/Query|Query]]: tìm nhãn điểm để cập nhật nội dung.

## Tự kiểm tra

1. Trong game, khái niệm này được dùng ở phần điểm hay tâm ngắm như thế nào?
2. Thử đổi một giá trị trong ví dụ phù hợp và dự đoán kết quả trước khi chạy.
3. Vì sao kết quả in đúng không đủ để kết luận giao diện hiển thị đúng?

Đã biên dịch và chạy ba ví dụ chung với Bevy 0.20.1, kết quả đúng như dự kiến. Chưa thử từng biến thể gây lỗi compiler; chưa xác nhận hiển thị thực tế vì ví dụ chỉ xử lý dữ liệu trong bộ nhớ.
