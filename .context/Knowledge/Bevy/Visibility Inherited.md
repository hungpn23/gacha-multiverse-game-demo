---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# Visibility::Inherited

**Mức độ** — Chưa đánh giá.

## Định nghĩa và liên hệ với HUD điểm

`Visibility::Inherited` là giá trị mặc định của `Visibility` trong Bevy 0.20.1. Entity ở cấp gốc được xem là hiện. Entity có cha lấy kết quả hiển thị của cha, nên cha ẩn thì con cũng ẩn. `Visibility::Hidden` đặt entity vào trạng thái ẩn. `Visibility::Visible` đặt entity vào trạng thái hiện trong cây, kể cả khi cha đang ẩn.

Trong `src/game/score.rs`, `spawn_score_hud` tạo nhãn điểm ở cấp gốc và đặt `Hidden` khi khởi động. Khi bắt đầu lượt chơi, `show_score_hud` đưa nhãn về `Inherited`, nên nhãn hiện. Nếu sau này HUD nằm trong một panel, `Inherited` cho phép ẩn HUD cùng panel bằng cách ẩn cha.

## Ví dụ chạy độc lập

Ví dụ giữ nguyên truy vấn và phép gán của `show_score_hud`. Nó thay phần vẽ chữ và chuyển màn bằng ba entity trong bộ nhớ. Sau một lần cập nhật, chương trình in trạng thái trong cây của nhãn ở cấp gốc và hai entity con của một panel ẩn.

Cần Cargo, Rust hỗ trợ edition 2024 và Bevy 0.20.1. Từ thư mục gốc dự án, chạy `mkdir -p tmp/visibility-inherited/src`. Lưu cấu hình sau vào `tmp/visibility-inherited/Cargo.toml`.

```toml
[package]
name = "visibility-inherited"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", default-features = false, features = ["bevy_camera"] }

[profile.dev]
debug = 0
```

Chép code sau vào `tmp/visibility-inherited/src/main.rs`. Chạy `cargo run --manifest-path tmp/visibility-inherited/Cargo.toml` từ thư mục gốc dự án. Chương trình in kết quả ra terminal.

```rust
use bevy::{
    app::TaskPoolPlugin, asset::AssetPlugin, camera::visibility::VisibilityPlugin,
    mesh::MeshPlugin, prelude::*, transform::TransformPlugin,
};

#[derive(Component)]
struct ScoreLabel;

fn show_score_hud(mut label: Single<&mut Visibility, With<ScoreLabel>>) {
    **label = Visibility::Inherited;
}

fn main() {
    let mut app = App::new();

    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        MeshPlugin,
        TransformPlugin,
        VisibilityPlugin,
    ));

    let world = app.world_mut();
    let root_hud = world.spawn((ScoreLabel, Visibility::Hidden)).id();
    let hidden_panel = world.spawn(Visibility::Hidden).id();
    let inherited_child = world
        .spawn((ChildOf(hidden_panel), Visibility::Inherited))
        .id();
    let visible_child = world
        .spawn((ChildOf(hidden_panel), Visibility::Visible))
        .id();

    app.add_systems(Update, show_score_hud);
    app.update();

    let world = app.world();

    for (name, entity) in [
        ("HUD ở cấp gốc", root_hud),
        ("Con dùng Inherited", inherited_child),
        ("Con dùng Visible", visible_child),
    ] {
        let is_visible = world.get::<InheritedVisibility>(entity).unwrap().get();

        println!("{name}: {is_visible}");
    }
}
```

Chương trình dự kiến in ba dòng sau.

```text
HUD ở cấp gốc: true
Con dùng Inherited: false
Con dùng Visible: true
```

## Thử thay đổi ví dụ

- Đổi `Visibility::Inherited` trong `show_score_hud` thành `Visibility::Unknown`. Compiler báo `E0599` vì enum `Visibility` không khai báo biến thể `Unknown`.
- Đổi `**label` thành `*label`. Compiler báo `E0308` vì đích có kiểu `Mut<Visibility>` trong khi giá trị gán có kiểu `Visibility`.
- Đổi `Visibility::Inherited` của `inherited_child` thành `Visibility::Visible`. Hai biến thể đều hợp lệ. Khi chạy, dòng `Con dùng Inherited` sẽ in `true` vì trạng thái `Visible` cho phép entity hiện trong cây khi cha đang ẩn.

Ví dụ và ba biến thể đã được kiểm tra bằng Cargo với Bevy 0.20.1 trong thư mục tạm. Phép kiểm tra quan sát trạng thái hiển thị trong cây qua terminal.

## Liên quan

- [[Knowledge/Bevy/Visibility|Visibility]] là component chứa ba chế độ hiển thị.
- [[Knowledge/Bevy/ChildOf|ChildOf]] xác định entity cha mà chế độ `Inherited` lấy trạng thái hiển thị.
- [[Knowledge/Bevy/Single|Single]] bọc kết quả truy vấn nhãn điểm. Với yêu cầu `&mut Visibility`, kết quả bên trong có kiểu [[Knowledge/Bevy/Mut|Mut<Visibility>]].
- [[Knowledge/Rust/Dereference|Dereference]] giải thích dấu `*` dùng để truy cập từng lớp.

[Tài liệu API Bevy về Visibility](https://docs.rs/bevy/latest/bevy/camera/visibility/enum.Visibility.html#variants)
