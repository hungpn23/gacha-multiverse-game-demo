---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# Timer

**Mức độ:** Chưa đánh giá.

`Timer` đếm thời gian theo khoảng thời gian được cung cấp cho nó. Có thể dùng một đồng hồ lặp lại 5 giây: mỗi lượt cập nhật gọi `tick(time.delta())`, rồi dùng `just_finished()` để kiểm tra có vừa qua mốc hay không. Nếu đồng hồ không được cập nhật bằng `tick`, nó không tự chạy.

Một lượt `tick` có thể vượt nhiều chu kỳ. `just_finished()` chỉ cho biết có ít nhất một chu kỳ vừa kết thúc, còn `times_finished_this_tick()` cho biết số chu kỳ. Ví dụ, nếu chỉ tạo nhiều nhất một kẻ địch trong một lượt cập nhật thì không tạo bù toàn bộ chu kỳ bị vượt; nếu giới hạn là 5 kẻ địch thì có thể bỏ qua chu kỳ khi đã đủ và kiểm tra lại ở chu kỳ kế tiếp.

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo tạo `tmp/timer-learning/src` và `tmp/timer-learning/Cargo.toml`:

```toml
[package]
name = "timer-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }

[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

Với ví dụ, chép toàn bộ code vào `tmp/timer-learning/src/main.rs` rồi chạy `cargo run --manifest-path tmp/timer-learning/Cargo.toml` từ root repo. Ví dụ tự cấp khoảng thời gian để minh họa, không mở cửa sổ; Cargo có thể cần tải dependency.

## Ví dụ — Chưa tới rồi tới mốc 5 giây

Mô phỏng đồng hồ sinh kẻ địch: sau 4 giây chưa đến mốc; thêm 1 giây thì vừa đến mốc. Dự kiến in `false` rồi `true`.

```rust
use bevy::prelude::*;
use std::time::Duration;

fn main() {
    let mut spawn_timer = Timer::from_seconds(5.0, TimerMode::Repeating);
    spawn_timer.tick(Duration::from_secs(4));
    println!("{}", spawn_timer.just_finished());
    spawn_timer.tick(Duration::from_secs(1));
    println!("{}", spawn_timer.just_finished());
}
```

Chạy: `cargo run --manifest-path tmp/timer-learning/Cargo.toml`.

**Thử lỗi compiler:** Bỏ `mut` ở `spawn_timer`; `tick` cần sửa đồng hồ. Nếu chọn sai số giây hoặc chế độ nhưng vẫn đúng kiểu, code vẫn biên dịch và hành vi lúc chạy sẽ sai với ý định.

## Liên quan

- [[Knowledge/Bevy/TimerMode|TimerMode]]: quy định lặp lại hay chỉ chạy một lần.

- [[Knowledge/Bevy/Time|Time]]: trong game cung cấp khoảng thời gian của lượt cập nhật để `tick`.

- [[Knowledge/Rust/Duration|Duration]]: biểu diễn khoảng thời gian được truyền cho `tick`.

- [[Knowledge/Bevy/ResMut|ResMut]]: cho system sửa đồng hồ được lưu dưới dạng resource.
