---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# PrimaryWindow

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`PrimaryWindow` là component đánh dấu cửa sổ chính. Có thể dùng nó để chọn đúng cửa sổ khi đọc trạng thái và điều khiển chuột. Việc có nhãn này không tự đảm bảo dữ liệu khác cùng tồn tại, cũng không tự tạo cửa sổ hệ điều hành. Ví dụ tạo dữ liệu cửa sổ trong bộ nhớ, không mở cửa sổ thật.

## Chuẩn bị chung

Cần Rust, Cargo và Bevy **0.20.1**. Từ root dự án, tạo thư mục và file cấu hình bằng các lệnh:

```sh
mkdir -p tmp/game-knowledge/src
cat > tmp/game-knowledge/Cargo.toml <<'TOML'
[package]
name = "game-knowledge"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
TOML
```

Ví dụ bên dưới là chương trình độc lập: chép toàn bộ code vào `tmp/game-knowledge/src/main.rs`, rồi chạy lệnh ghi dưới ví dụ. Cần dependency đã tải hoặc kết nối mạng. Ví dụ mô phỏng phần logic liên quan, không mở cửa sổ đồ họa.

## Ví dụ — Nhận biết cửa sổ chính

Mục đích: Tạo một đối tượng có dấu cửa sổ chính.

```rust
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
fn main() {
    let mut world = World::new();
    let created = world.spawn((Window::default(), PrimaryWindow));
    let entity = created.id();
    let primary = world.get::<PrimaryWindow>(entity);
    println!("{}", primary.is_some());
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
true
```

**Thử lỗi compiler:** Đổi `PrimaryWindow` thành `PrimaryWindow()`; đây là unit struct.

## Kiểm tra và giới hạn

Ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/Window|Window]]: chứa thông tin cửa sổ được đánh dấu chính.
- [[Knowledge/Bevy/With|With]]: lọc entity có dấu PrimaryWindow.
- [[Knowledge/Bevy/Single|Single]]: yêu cầu đúng một cửa sổ khớp bộ lọc.
