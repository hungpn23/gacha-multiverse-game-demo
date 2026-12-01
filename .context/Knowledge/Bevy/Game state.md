---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Game state

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi dùng

State là giá trị biểu diễn giai đoạn hiện tại, ví dụ Menu, Playing, GameOver. `init_state` đăng ký và khởi tạo state; `NextState::set` yêu cầu chuyển ở lần xử lý chuyển state; `OnEnter`/`OnExit` chạy khi đi vào/rời giá trị tương ứng. `run_if(in_state(...))` điều kiện hóa system cập nhật. Trong game, `DespawnOnExit` giúp dọn UI khi rời màn. Dùng state khi các giai đoạn cần hành vi và vòng đời khác nhau.

## Điều kiện chạy

Cần Rust hỗ trợ edition 2024, Cargo và Bevy 0.20.1. Từ root repo, tạo `tmp/review-bevy/src` và file `tmp/review-bevy/Cargo.toml`:

```toml
[package]
name = "review-bevy"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Với mỗi ví dụ, chép toàn bộ code vào `tmp/review-bevy/src/main.rs`; chạy `cargo run --manifest-path tmp/review-bevy/Cargo.toml` từ root. Các ví dụ độc lập, giản lược từ game và không mở cửa sổ. Cargo có thể cần tải dependency nếu chưa có trong cache.

## Ví dụ 1 — State mặc định

```rust
use bevy::{prelude::*, state::app::StatesPlugin};
#[derive(States, Default, Clone, Eq, PartialEq, Hash, Debug)]
enum Mode { #[default] Menu, Playing }
fn main() {
    let mut app = App::new();
    app.add_plugins(StatesPlugin);
    app.init_state::<Mode>();
    let world = app.world();
    let state = world.resource::<State<Mode>>();
    println!("{:?}", state.get());
}
```

Kết quả dự kiến: `Menu`.

**Thử lỗi compiler:** Bỏ `States` khỏi derive: Mode không thỏa trait cần cho init_state.

## Ví dụ 2 — Chuyển trạng thái

```rust
use bevy::{prelude::*, state::app::StatesPlugin};
#[derive(States, Default, Clone, Eq, PartialEq, Hash, Debug)]
enum Mode { #[default] Menu, Playing }
fn main() {
    let mut app = App::new();
    app.add_plugins(StatesPlugin);
    app.init_state::<Mode>();
    let world = app.world_mut();
    let mut next_state = world.resource_mut::<NextState<Mode>>();
    next_state.set(Mode::Playing);
    app.update();
    let world = app.world();
    let state = world.resource::<State<Mode>>();
    println!("{:?}", state.get());
}
```

Kết quả dự kiến: `Playing`.

**Thử lỗi compiler:** Dùng `set("Playing")`: set cần Mode, không phải chuỗi.

## Ví dụ 3 — Chạy khi vào màn

```rust
use bevy::{prelude::*, state::app::StatesPlugin};
#[derive(States, Default, Clone, Eq, PartialEq, Hash, Debug)]
enum Mode { #[default] Menu, Playing }
fn entered() { println!("entered menu"); }
fn main() {
    let mut app = App::new();
    app.add_plugins(StatesPlugin);
    app.init_state::<Mode>();
    app.add_systems(OnEnter(Mode::Menu), entered);
    app.update();
}
```

Kết quả dự kiến: `entered menu`.

**Thử lỗi compiler:** Đổi `Mode::Menu` thành `Mode::Unknown`: enum không có biến thể đó.

## Kiểm tra và liên hệ

Đã biên dịch và chạy các ví dụ bằng Bevy 0.20.1; đây là kiểm tra không có cửa sổ, không chứng minh giao diện hoặc hình ảnh của game.

- [[Knowledge/Bevy/Startup|Startup]] và [[Knowledge/Bevy/Update|Update]] là các giai đoạn cập nhật; [[Knowledge/Rust/Enum|Enum]] tạo các giá trị trạng thái.
- [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|Bộ review theo task]] chỉ ra các vị trí trong game.

## Tự kiểm tra

Thêm system OnEnter(Mode::Playing) và dự đoán thời điểm được gọi sau NextState::set.
