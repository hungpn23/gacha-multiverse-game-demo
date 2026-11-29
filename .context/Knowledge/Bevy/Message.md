---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# Message

**Mức độ:** Chưa đánh giá.

`Message` định nghĩa kiểu thông tin được gửi giữa các system. Dùng khi một việc như nhặt coin cần thông báo cho những phần khác mà bên nhặt không trực tiếp gọi xử lý điểm. Trong game, `CoinCollected` không có dữ liệu: mỗi lần gửi tương ứng một coin.

Message là dữ liệu tồn tại ngắn hạn, không phải nơi lưu điểm lâu dài. Các ví dụ dưới đây giản lược game: không có đồ họa hay tính khoảng cách, chỉ mô phỏng việc coin đã được nhặt.

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo tạo `tmp/message-learning/src` và file `tmp/message-learning/Cargo.toml`:

```toml
[package]
name = "message-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }

[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

Với từng ví dụ độc lập, chép toàn bộ code vào `tmp/message-learning/src/main.rs` rồi chạy `cargo run --manifest-path tmp/message-learning/Cargo.toml`. Các ví dụ không mở cửa sổ; Cargo có thể cần tải dependency.

## Ví dụ 1 — Một coin được nhặt

Một thông báo tương ứng một coin; kết quả dự kiến là `Nhặt 1 coin`.

```rust
use bevy::prelude::*;

#[derive(Message)]
struct CoinCollected;

fn collect(mut writer: MessageWriter<CoinCollected>) {
    writer.write(CoinCollected);
}

fn show(mut reader: MessageReader<CoinCollected>) {
    for _ in reader.read() {
        println!("Nhặt 1 coin");
    }
}

fn main() {
    let mut app = App::new();
    app.add_message::<CoinCollected>();
    app.add_systems(Update, collect);
    app.add_systems(Update, show.after(collect));
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/message-learning/Cargo.toml`.

**Thử lỗi compiler:** Bỏ `#[derive(Message)]` khỏi `CoinCollected`; kiểu này không đáp ứng yêu cầu của hệ thống message. Bỏ đăng ký `app.add_message` có thể vẫn biên dịch nhưng system thiếu dữ liệu message khi chạy; đây là lỗi runtime.

## Ví dụ 2 — Thông báo mang số điểm

Mỗi coin có thể mang điểm riêng; kết quả dự kiến lần lượt là `Điểm nhận: 1` và `Điểm nhận: 3`.

```rust
use bevy::prelude::*;

#[derive(Message)]
struct CoinCollected { points: u32 }

fn collect(mut writer: MessageWriter<CoinCollected>) {
    writer.write(CoinCollected { points: 1 });
    writer.write(CoinCollected { points: 3 });
}

fn show(mut reader: MessageReader<CoinCollected>) {
    for coin in reader.read() {
        println!("Điểm nhận: {}", coin.points);
    }
}

fn main() {
    let mut app = App::new();
    app.add_message::<CoinCollected>();
    app.add_systems(Update, collect);
    app.add_systems(Update, show.after(collect));
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/message-learning/Cargo.toml`.

**Thử lỗi compiler:** Thay `points: 1` bằng `points: "1"`; trường `u32` không nhận chuỗi. Bỏ đăng ký `app.add_message` có thể vẫn biên dịch nhưng system thiếu dữ liệu message khi chạy; đây là lỗi runtime.

## Ví dụ 3 — Điểm và phản hồi đọc độc lập

Hai system cùng nhận tin một coin; ví dụ đếm phản hồi thay cho phát âm thanh. Kết quả: `Điểm: 1, phản hồi: 1`.

```rust
use bevy::prelude::*;

#[derive(Message)]
struct CoinCollected;
#[derive(Resource)]
struct Score(u32);
#[derive(Resource)]
struct FeedbackCount(u32);

fn collect(mut writer: MessageWriter<CoinCollected>) {
    writer.write(CoinCollected);
}

fn add_points(mut reader: MessageReader<CoinCollected>, mut score: ResMut<Score>) {
    for _ in reader.read() { score.0 += 1; }
}

fn count_feedback(mut reader: MessageReader<CoinCollected>, mut feedback: ResMut<FeedbackCount>) {
    for _ in reader.read() { feedback.0 += 1; }
}

fn main() {
    let mut app = App::new();
    app.add_message::<CoinCollected>();
    app.insert_resource(Score(0));
    app.insert_resource(FeedbackCount(0));
    app.add_systems(Update, collect);
    app.add_systems(Update, add_points.after(collect));
    app.add_systems(Update, count_feedback.after(collect));
    app.update();
    let world = app.world();
    let score = world.resource::<Score>();
    let feedback = world.resource::<FeedbackCount>();
    println!("Điểm: {}, phản hồi: {}", score.0, feedback.0);
}
```

Chạy: `cargo run --manifest-path tmp/message-learning/Cargo.toml`.

**Thử lỗi compiler:** Bỏ `#[derive(Message)]` khỏi `CoinCollected`; các tham số gửi và đọc không đáp ứng yêu cầu message. Bỏ đăng ký `app.add_message` có thể vẫn biên dịch nhưng system thiếu dữ liệu message khi chạy; đây là lỗi runtime.

## Liên quan

- [[Knowledge/Bevy/MessageWriter|MessageWriter]]: gửi thông tin sau khi nhặt coin.
- [[Knowledge/Bevy/MessageReader|MessageReader]]: cho từng system đọc thông tin riêng.
- [[Knowledge/Bevy/add_message|add_message]]: đăng ký kiểu message trước khi dùng.
- [[Knowledge/Bevy/IntoScheduleConfigs|IntoScheduleConfigs]]: sắp thứ tự gửi trước đọc trong cùng lượt cập nhật.

## Tự kiểm tra

1. Chuyện gì xảy ra nếu chưa đăng ký kiểu message?
2. Một coin được nhặt hai lần thì code cần gửi bao nhiêu thông báo?
3. Vì sao hai system độc lập có thể cùng xử lý một thông báo?

Đã biên dịch và chạy ba ví dụ với Bevy 0.20.1, kết quả đúng như dự kiến. Chưa kiểm tra đồ họa hoặc âm thanh; ví dụ phản hồi chỉ tăng bộ đếm.
