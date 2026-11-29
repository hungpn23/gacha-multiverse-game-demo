---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Startup

**Mức độ:** Chưa đánh giá.

## Startup là gì?

`Startup` là schedule — một nhóm công việc được ứng dụng sắp xếp để chạy — dành cho giai đoạn khởi tạo. Trong vòng chạy mặc định của Bevy 0.20.1, `Startup` chạy **một lần khi ứng dụng bắt đầu**, trước các lần chạy thông thường của [[Knowledge/Bevy/Update|Update]]. Đây là cách chạy mặc định; việc tự chạy schedule hoặc cấu hình vòng chạy khác có thể thay đổi hành vi.

Đăng ký một system vào `Startup` khi nó cần chuẩn bị dữ liệu hoặc cảnh ban đầu, chẳng hạn tạo sàn và góc nhìn. Đăng ký không làm system chạy ngay tại dòng `add_systems`: nó chạy khi ứng dụng cập nhật theo lịch.

```text
Khởi tạo ứng dụng → Startup → Update → Update → Update → ...
                      một lần    các lần cập nhật tiếp theo
```

Trong code hiện tại, `setup_scene` được đăng ký với `Startup`; cảnh được thiết lập khi ứng dụng bắt đầu, không được tạo lại chỉ vì có thêm một lần cập nhật.

## Chuẩn bị

Cần Rust, Cargo và Bevy **0.20.1**. Từ root repo, tạo thư mục `tmp/schedule-learning/src`, sau đó tạo `tmp/schedule-learning/Cargo.toml`:

```toml
[package]
name = "schedule-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Mỗi ví dụ là một chương trình độc lập: sao chép toàn bộ code của ví dụ vào `tmp/schedule-learning/src/main.rs`, rồi chạy lệnh ngay sau ví dụ. Các ví dụ dùng `app.update()` để chủ động thực hiện một lượt cập nhật; không mở cửa sổ. Cargo có thể cần tải dependency.

## Ví dụ 1 — Chạy một lần

Mục đích: thấy `Startup` không chạy lại khi ứng dụng cập nhật lần thứ hai.

```rust
use bevy::prelude::*;

fn setup() {
    println!("khoi tao");
}

fn main() {
    let mut app = App::new();
    app.add_systems(Startup, setup);
    app.update();
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/schedule-learning/Cargo.toml`. Kết quả dự kiến: in `khoi tao` đúng một lần.

**Thử lỗi compiler:** thay `Startup` bằng `StartupMissing`; compiler không tìm thấy tên này.

## Ví dụ 2 — Đăng ký chưa chạy ngay

Mục đích: phân biệt đăng ký công việc và thời điểm nó được thực hiện.

```rust
use bevy::prelude::*;

fn setup() {
    println!("khoi tao");
}

fn main() {
    let mut app = App::new();
    app.add_systems(Startup, setup);
    println!("da dang ky");
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/schedule-learning/Cargo.toml`. Kết quả dự kiến: `da dang ky` trước, rồi `khoi tao`.

**Thử lỗi compiler:** thay `setup` trong `add_systems` bằng `setup_missing`; compiler không tìm thấy hàm đó.

## Ví dụ 3 — Khởi tạo trước khi cập nhật

Mục đích: quan sát thứ tự hai giai đoạn trong một lần cập nhật đầu tiên.

```rust
use bevy::prelude::*;

fn setup() {
    println!("khoi tao");
}

fn tick() {
    println!("cap nhat");
}

fn main() {
    let mut app = App::new();
    app.add_systems(Startup, setup);
    app.add_systems(Update, tick);
    app.update();
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/schedule-learning/Cargo.toml`. Kết quả dự kiến: `khoi tao`, rồi `cap nhat` hai lần. Nếu vô tình đăng ký `setup` vào `Update`, chương trình vẫn có thể biên dịch nhưng sẽ chạy thiết lập nhiều lần — đây là sai hành vi lúc chạy, không phải lỗi compiler.

**Thử lỗi compiler:** bỏ dấu phẩy giữa `Startup` và `setup` trong `add_systems`; lời gọi sai cú pháp.

## Liên hệ

- [[Maps/Bevy foundations|Kiến thức nền Bevy]]: giới thiệu system và schedule; hữu ích để hiểu một hàm được đăng ký như thế nào.
- [[Knowledge/Bevy/Update|Update]]: giai đoạn cập nhật lặp lại sau khởi tạo.
- [[Knowledge/Bevy/Commands|Commands]]: một system khởi tạo có thể dùng nó để yêu cầu tạo đối tượng.

## Kiểm tra

Các mô tả thứ tự được đối chiếu với mã Bevy 0.20.1. Đã biên dịch và chạy cả ba ví dụ bằng Cargo với Bevy 0.20.1 trong một dự án tạm; kết quả đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/schedule-learning`; các ví dụ không mở cửa sổ.

## Tự kiểm tra

1. Đăng ký một hàm vào `Startup` có khiến hàm chạy ngay tại dòng đăng ký không?
2. Nếu tạo sàn trong `Update`, điều gì có thể xảy ra sau nhiều lần cập nhật?
3. Trong ví dụ 3, hàm nào chạy trước ở lần cập nhật đầu tiên?
