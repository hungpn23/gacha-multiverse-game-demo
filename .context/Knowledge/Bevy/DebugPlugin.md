---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# DebugPlugin

**Mức độ** — Chưa đánh giá.

## Định nghĩa

`DebugPlugin` ở đây là tên do dự án chọn cho một `Plugin` gom công cụ quan sát game khi phát triển, chẳng hạn in tọa độ nhân vật hoặc hiển thị vùng va chạm. Điểm lắp ráp ứng dụng chọn có đăng ký plugin này hay không. Mỗi tính năng chơi tự đăng ký phần xử lý của nó và có thể cung cấp dữ liệu cho công cụ debug đọc.

Với game này, một bản debug có thể hiển thị hàng hiện tại của nhân vật để xem việc nhảy từng ô. Ví dụ dùng một giá trị hàng cố định và in ra terminal để minh họa cách đăng ký riêng công cụ quan sát.

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo, chạy `mkdir -p tmp/bevy-debug-plugin/src`, rồi tạo `tmp/bevy-debug-plugin/Cargo.toml` với nội dung sau.

```toml
[package]
name = "bevy-debug-plugin-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

## Ví dụ

Chép toàn bộ vào `tmp/bevy-debug-plugin/src/main.rs`. `DebugPlugin` đọc hàng của nhân vật một lần khi khởi tạo ứng dụng.

```rust
use bevy::prelude::*;

#[derive(Resource)]
struct PlayerRow(i32);

struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, print_player_row);
    }
}

fn print_player_row(row: Res<PlayerRow>) {
    println!("Hàng của nhân vật = {}", row.0);
}

fn main() {
    let mut app = App::new();

    app.insert_resource(PlayerRow(-3));
    app.add_plugins(DebugPlugin);
    app.update();
}
```

Chạy `cargo run --manifest-path tmp/bevy-debug-plugin/Cargo.toml`. Terminal in `Hàng của nhân vật = -3`.

## Thử thay đổi

- Xóa khối `impl Plugin for DebugPlugin` và giữ `app.add_plugins(DebugPlugin)`. Compiler từ chối vì kiểu còn lại chưa đáp ứng yêu cầu để được đăng ký qua `add_plugins`.
- Khôi phục `impl Plugin` rồi xóa dòng `app.add_plugins(DebugPlugin)`. Ứng dụng vẫn cập nhật và giữ `PlayerRow`. System in tọa độ chỉ được đăng ký khi có plugin.

## Kiểm tra

Đã chạy trong một dự án Cargo tạm dùng Bevy 0.20.1. Đăng ký plugin in hàng `-3`, bỏ đăng ký thì lượt cập nhật kết thúc với terminal trống. Bỏ `impl Plugin` báo `E0277` tại `add_plugins`.

## Liên hệ

- [[Maps/Bevy foundations#Kiến thức nền Bevy|Kiến thức nền Bevy]] giới thiệu `Plugin` và `Resource`.
- [[Knowledge/Bevy/Startup|Startup]] là giai đoạn chạy system quan sát một lần trong ví dụ.
