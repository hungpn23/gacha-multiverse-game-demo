---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Update

**Mức độ:** Chưa đánh giá.

## Update là gì?

`Update` là schedule — nhóm công việc được sắp xếp để chạy — cho logic cập nhật thông thường. Trong vòng chạy mặc định của Bevy 0.20.1, giai đoạn này chạy mỗi lượt cập nhật chính, sau [[Knowledge/Bevy/Startup|Startup]]. Dùng nó khi công việc cần được xét thường xuyên, chẳng hạn đọc bàn phím hoặc thay đổi vị trí.

Trong một ứng dụng đồ họa thông thường, `Update` thường gắn với nhịp tạo hình ảnh. Để hiểu rõ hơn, hãy phân biệt lượt cập nhật với [[Knowledge/Game-Development/Frame|frame]]: một chương trình có thể cập nhật mà không vẽ cửa sổ, và không nên mặc định mọi loại cập nhật luôn tương ứng một hình đã xuất hiện trên màn hình.

`Update` không đảm bảo mọi system trong cùng schedule chạy theo thứ tự đăng ký. Nếu cần thứ tự cụ thể, phải cấu hình rõ. Nhịp cập nhật cũng không được giả định luôn giống nhau, nên chuyển động theo thời gian cần tính khoảng thời gian đã trôi qua.

## Chuẩn bị

Cần Rust, Cargo và Bevy **0.20.1**. Từ root repo tạo `tmp/schedule-learning/src` và file `tmp/schedule-learning/Cargo.toml`:

```toml
[package]
name = "schedule-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Mỗi ví dụ độc lập: sao chép toàn bộ vào `tmp/schedule-learning/src/main.rs`, rồi chạy lệnh dưới ví dụ. `app.update()` ở đây thực hiện một lượt cập nhật thủ công; chương trình không mở cửa sổ. Cargo có thể cần tải dependency.

## Ví dụ 1 — Hai lượt cập nhật

Mục đích: thấy system chạy lại ở mỗi lượt.

```rust
use bevy::prelude::*;

fn tick() {
    println!("cap nhat");
}

fn main() {
    let mut app = App::new();
    app.add_systems(Update, tick);
    app.update();
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/schedule-learning/Cargo.toml`. Kết quả dự kiến: in `cap nhat` hai lần.

**Thử lỗi compiler:** thay `Update` bằng `UpdateMissing`; compiler không tìm thấy tên này.

## Ví dụ 2 — Cập nhật dữ liệu

Mục đích: thấy mỗi lượt có thể thay đổi dữ liệu đã tồn tại.

```rust
use bevy::prelude::*;

#[derive(Resource)]
struct Counter(u32);

fn tick(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Counter(0));
    app.add_systems(Update, tick);
    app.update();
    app.update();
    let world = app.world();
    let counter = world.resource::<Counter>();
    println!("{}", counter.0);
}
```

Chạy: `cargo run --manifest-path tmp/schedule-learning/Cargo.toml`. Kết quả dự kiến: `2`.

**Thử lỗi compiler:** đổi `ResMut<Counter>` thành `Res<Counter>`; system không có quyền sửa giá trị.

## Ví dụ 3 — Không có cập nhật thì chưa chạy

Mục đích: phân biệt đăng ký công việc với thực thi.

```rust
use bevy::prelude::*;

fn tick() {
    println!("cap nhat");
}

fn main() {
    let mut app = App::new();
    app.add_systems(Update, tick);
    println!("chua cap nhat");
}
```

Chạy: `cargo run --manifest-path tmp/schedule-learning/Cargo.toml`. Kết quả dự kiến: chỉ in `chua cap nhat`; không có lời gọi `app.update()`. Thiếu cập nhật là hành vi lúc chạy, compiler không báo lỗi.

**Thử lỗi compiler:** đổi tên `tick` thành `tick_missing` tại `add_systems`; compiler không tìm thấy hàm.

## Liên hệ

- [[Knowledge/Bevy/Startup|Startup]]: thiết lập ban đầu trước vòng cập nhật thông thường.
- [[Knowledge/Bevy/Time|Time]]: thông tin thời gian để tính lượng thay đổi phù hợp giữa các lượt.
- [[Knowledge/Game-Development/Frame|Frame]]: hình ảnh trong chuỗi hiển thị, liên quan đến nhịp cập nhật nhưng không đồng nhất với mọi lượt cập nhật.
- [[Knowledge/Bevy/ResMut|ResMut]]: dùng để sửa dữ liệu dùng chung trong ví dụ 2.

## Kiểm tra

Các mô tả thứ tự được đối chiếu với mã Bevy 0.20.1. Đã biên dịch và chạy cả ba ví dụ bằng Cargo với Bevy 0.20.1 trong một dự án tạm; kết quả đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/schedule-learning`; các ví dụ không mở cửa sổ.

## Tự kiểm tra

1. Vì sao hàm trong ví dụ 1 in hai lần?
2. Nếu đặt tốc độ cố định cho mỗi lượt cập nhật, chuyện gì có thể xảy ra khi số lượt mỗi giây thay đổi?
3. `Update` và một hình thực sự xuất hiện trên màn hình có bắt buộc là cùng một việc không?
