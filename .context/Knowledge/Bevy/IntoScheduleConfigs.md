---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# IntoScheduleConfigs

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`IntoScheduleConfigs` là trait cung cấp cách chuyển và cấu hình system hoặc tập system khi đăng ký, bao gồm các phương thức như `before` và `after`. `src/main.rs` đưa trait này vào phạm vi để gọi `before` trên hàm cập nhật chuột. Phương thức mô tả quan hệ thứ tự, không tự chạy hàm ngay. Ví dụ mô phỏng một lượt game bằng `app.update()`.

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

Mỗi ví dụ bên dưới là chương trình độc lập: chép toàn bộ code vào `tmp/game-knowledge/src/main.rs`, rồi chạy lệnh ghi dưới ví dụ. Cần dependency đã tải hoặc kết nối mạng. Các ví dụ mô phỏng phần logic liên quan, không mở cửa sổ đồ họa.

## Ví dụ 1 — Cấu hình before

Mục đích: Xử lý chuột rồi đọc trạng thái nhìn quanh.

```rust
use bevy::app::{App, Update};
use bevy::prelude::{IntoScheduleConfigs, Res, ResMut, Resource};
#[derive(Resource)]
struct CursorLocked(bool);
fn release(mut cursor: ResMut<CursorLocked>) { cursor.0 = false; }
fn look(cursor: Res<CursorLocked>) { println!("{}", cursor.0); }
fn main() {
    let mut app = App::new();
    app.insert_resource(CursorLocked(true));
    app.add_systems(Update, release.before(look));
    app.add_systems(Update, look);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
false
```

**Thử lỗi compiler:** Xóa dòng import IntoScheduleConfigs: lời gọi before không có trait tương ứng trong phạm vi.

## Ví dụ 2 — Cấu hình after

Mục đích: Đọc trạng thái sau khi khóa chuột.

```rust
use bevy::app::{App, Update};
use bevy::prelude::{IntoScheduleConfigs, Res, ResMut, Resource};
#[derive(Resource)]
struct CursorLocked(bool);
fn lock_cursor(mut cursor: ResMut<CursorLocked>) { cursor.0 = true; }
fn look(cursor: Res<CursorLocked>) { println!("{}", cursor.0); }
fn main() {
    let mut app = App::new();
    app.insert_resource(CursorLocked(false));
    app.add_systems(Update, lock_cursor);
    app.add_systems(Update, look.after(lock_cursor));
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
true
```

**Thử lỗi compiler:** Xóa IntoScheduleConfigs khỏi import: không tìm thấy phương thức after trên hàm.

## Ví dụ 3 — Cấu hình không chạy ngay

Mục đích: Đăng ký trước, chỉ khi app cập nhật mới in.

```rust
use bevy::app::{App, Update};
use bevy::prelude::IntoScheduleConfigs;
fn lock_cursor() { println!("chạy"); }
fn look() {}
fn main() {
    let mut app = App::new();
    app.add_systems(Update, lock_cursor.before(look));
    println!("đăng ký");
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
đăng ký
chạy
```

**Thử lỗi compiler:** Đổi Update thành tên chưa khai báo: compiler không tìm thấy tên.

## Kiểm tra và giới hạn

Các ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/before|before]]: là phương thức được game dùng để quy định thứ tự.
- [[Knowledge/Bevy/Update|Update]]: là schedule mà game đăng ký các system này.

## Tự kiểm tra

1. `IntoScheduleConfigs` phục vụ bước nào trong logic của game?
2. Chọn một ví dụ, dự đoán điều xảy ra nếu đổi dữ liệu liên quan rồi chạy lại.
3. Phân biệt lỗi compiler với trường hợp chạy được nhưng hành vi không đúng mong muốn.
