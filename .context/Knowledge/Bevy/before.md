---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# before

**Mức độ:** Chưa đánh giá.

## Định nghĩa và liên hệ với game

`.before(...)` khai báo thứ tự giữa các system hoặc tập system trong cùng schedule: bên trái được xếp trước bên phải. Game dùng nó để cập nhật trạng thái khóa chuột trước khi xét nhìn quanh, tránh đọc trạng thái cũ do thứ tự không xác định. Khai báo thứ tự không tự đăng ký system đích và không đảm bảo system đích sẽ chạy nếu điều kiện riêng không cho phép. Ví dụ chỉ mô phỏng dữ liệu, không mở game.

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

## Ví dụ 1 — Nhả trước khi nhìn

Mục đích: Cập nhật trạng thái trước khi đọc.

```rust
use bevy::prelude::*;
#[derive(Resource)]
struct CursorLocked(bool);
fn release(mut cursor_locked: ResMut<CursorLocked>) { cursor_locked.0 = false; }
fn look(cursor_locked: Res<CursorLocked>) { println!("{}", cursor_locked.0); }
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

**Thử lỗi compiler:** Đổi `before(look)` thành `before(look_missing)`: compiler không tìm thấy tên look_missing.

## Ví dụ 2 — Khóa trước khi nhìn

Mục đích: Trạng thái được khóa trước khi kiểm tra.

```rust
use bevy::prelude::*;
#[derive(Resource)]
struct CursorLocked(bool);
fn lock_cursor(mut cursor_locked: ResMut<CursorLocked>) { cursor_locked.0 = true; }
fn look(cursor_locked: Res<CursorLocked>) { println!("{}", cursor_locked.0); }
fn main() {
    let mut app = App::new();
    app.insert_resource(CursorLocked(false));
    app.add_systems(Update, lock_cursor.before(look));
    app.add_systems(Update, look);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
true
```

**Thử lỗi compiler:** Đổi `CursorLocked(true)` thành `CursorLocked("true")`: trường cần bool.

## Ví dụ 3 — Không tự đăng ký system đích

Mục đích: Chỉ đăng ký công việc đổi trạng thái nên không in dòng của look.

```rust
use bevy::prelude::*;
#[derive(Resource)]
struct CursorLocked(bool);
fn lock_cursor(mut cursor_locked: ResMut<CursorLocked>) { cursor_locked.0 = true; }
fn look(_cursor_locked: Res<CursorLocked>) { println!("nhìn quanh"); }
fn main() {
    let mut app = App::new();
    app.insert_resource(CursorLocked(false));
    app.add_systems(Update, lock_cursor.before(look));
    app.update();
    println!("xong");
}
```

Chạy: `cargo run --manifest-path tmp/game-knowledge/Cargo.toml`. Kết quả dự kiến trên stdout:

```text
xong
```

**Thử lỗi compiler:** Đổi `before(look)` thành `before(unknown)`: compiler không tìm thấy tên unknown.

## Kiểm tra và giới hạn

Các ví dụ được kiểm tra riêng bằng Cargo với Bevy 0.20.1 và `dynamic_linking` trong thư mục tạm; kết quả stdout đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/game-knowledge`. Ví dụ không xác minh cửa sổ, chuột hoặc xử lý đồ họa của hệ điều hành.

## Liên hệ

- [[Knowledge/Bevy/Update|Update]]: là schedule chứa các system được sắp thứ tự trong game.
- [[Knowledge/Bevy/IntoScheduleConfigs|IntoScheduleConfigs]]: cung cấp phương thức before.

## Tự kiểm tra

1. `before` phục vụ bước nào trong logic của game?
2. Chọn một ví dụ, dự đoán điều xảy ra nếu đổi dữ liệu liên quan rồi chạy lại.
3. Phân biệt lỗi compiler với trường hợp chạy được nhưng hành vi không đúng mong muốn.
