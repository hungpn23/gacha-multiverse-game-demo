---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# Component design

**Mức độ** — Chưa đánh giá.

## Khi nào nên tách một component

Component là một đơn vị dữ liệu hoặc dấu hiệu gắn với entity theo kiểu. Bevy dùng kiểu component để chọn entity và cấp quyền đọc, ghi cho system. Một trường bên trong component được truy cập qua component chứa nó. Một bundle gom các component để gắn lên cùng một entity, sau đó system truy cập từng kiểu mà nó cần.

- **Tách khi có nhu cầu truy cập độc lập.** Nếu một system thường xuyên chỉ cần đọc, sửa hoặc lọc theo một phần dữ liệu, việc tách cho phép khai báo đúng phần nó dùng. Ưu tiên component có sẵn nếu Bevy đã xử lý dữ liệu đó.
- **Tách khi phần dữ liệu có ý nghĩa độc lập trên nhiều loại đối tượng hoặc cần được gắn, gỡ riêng.** Nếu system chỉ cần biết một dấu hiệu có mặt hay không, component có thể không cần trường nào.
- **Gom khi các trường cùng mô tả một trạng thái.** Nếu cùng một đoạn xử lý khởi tạo, cập nhật và kết thúc cả nhóm, một kiểu chung giữ quan hệ giữa các trường dễ thấy. Một bước nhảy có điểm đầu, điểm cuối, ô đích và thời gian đã trôi qua.

## Áp dụng vào player

- Entity cha được tạo bằng `PlayerBundle` trong `src/player.rs`. `Player` giữ trạng thái gameplay. `Transform` lưu vị trí, hướng xoay và tỉ lệ trong cảnh. `Visibility` tham gia cơ chế ẩn, hiện của Bevy. Va chạm xe trong `src/scene.rs` dùng `Single<&mut Transform, With<Player>>` để sửa riêng `Transform` trên entity có `Player`.
- `grid_position` là ô trên lưới, còn `Transform.translation` là tọa độ của nhân vật trong cảnh. Khi nhảy giữa hai ô, `move_player` thay đổi tọa độ qua từng lượt cập nhật. Tới lúc đáp, hàm mới ghi ô đích vào `grid_position`. `update_score` trong `src/game.rs` chỉ cần hàng của ô đã ghi nhận.
- `grid_position` có thể thành `GridPosition` nếu nhiều đối tượng cùng cần được truy vấn theo ô hoặc nếu truy cập vị trí lưới độc lập trở nên quan trọng. Với cấu trúc hiện tại, các nơi đọc nó đều đang làm việc với player cụ thể, nên giữ trường trong `Player` vẫn hợp lý.
- `Hop` là nhóm dữ liệu của một lần nhảy, nằm trong `Player.hop`. `buffered_direction` nằm ngoài `Hop` vì lệnh chờ còn được dùng để bắt đầu lần nhảy sau. `riding_log_entity` được logic đi gỗ cập nhật và được xóa khi bắt đầu nhảy. Sự có mặt của một giá trị tùy chọn tự nó chưa tạo nhu cầu tách component.

## Ví dụ độc lập

Ví dụ giả định game có thêm một đối tượng cùng đứng trên lưới. Tách `GridPosition` để lấy vị trí của cả hai đối tượng hoặc lấy riêng vị trí của player. Dữ liệu `Hop` vẫn nằm trong `Player`. Để tập trung vào cách truy vấn, vị trí lưới chỉ có hàng và lần nhảy chỉ có hàng đích. Ví dụ chạy trong terminal.

Cần Cargo, Rust hỗ trợ edition 2024 và dependency `bevy_ecs` **0.20.1**. Từ root repo, tạo `tmp/bevy-component-design/src`. Đặt nội dung sau ở `tmp/bevy-component-design/Cargo.toml`.

```toml
[package]
name = "bevy-component-design"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy_ecs = { version = "=0.20.1", default-features = false, features = ["std"] }
```

Chép đoạn sau vào `tmp/bevy-component-design/src/main.rs`.

```rust
use bevy_ecs::prelude::*;

#[derive(Component)]
struct GridPosition {
    row: i32,
}

#[derive(Component)]
struct Player {
    hop: Option<Hop>,
}

struct Hop {
    destination_row: i32,
}

fn main() {
    let mut world = World::new();

    world.spawn((
        Player {
            hop: Some(Hop {
                destination_row: -4,
            }),
        },
        GridPosition { row: -3 },
    ));
    world.spawn(GridPosition { row: -2 });

    let mut grid_positions = world.query::<&GridPosition>();
    let grid_entity_count = grid_positions.iter(&world).count();

    println!("Số đối tượng trên lưới: {grid_entity_count}");

    let mut player_positions = world.query_filtered::<&GridPosition, With<Player>>();

    for position in player_positions.iter(&world) {
        println!("Hàng của player: {}", position.row);
    }

    let mut players = world.query::<&Player>();

    for player in players.iter(&world) {
        if let Some(hop) = &player.hop {
            println!("Hàng đích của lần nhảy: {}", hop.destination_row);
        }
    }
}
```

Từ root repo, chạy `cp Cargo.lock tmp/bevy-component-design/Cargo.lock` để dùng các phiên bản dependency đã chốt của game. Sau đó chạy `cargo run --manifest-path tmp/bevy-component-design/Cargo.toml`.

Kết quả dự kiến gồm `Số đối tượng trên lưới: 2`, `Hàng của player: -3` và `Hàng đích của lần nhảy: -4`.

## Thử thay đổi

- Bỏ `#[derive(Component)]` ở `GridPosition`. Compiler báo `GridPosition` không đáp ứng yêu cầu của truy vấn `&GridPosition` và không thể gắn trực tiếp bằng cách gọi `spawn` trong ví dụ.
- Thêm trường `grid_position: GridPosition` vào `Player`. Chuyển `GridPosition { row: -3 }` vào trường mới và gọi `world.spawn` với riêng giá trị `Player`. Chương trình vẫn biên dịch. Truy vấn vị trí player trả về 0 kết quả vì entity player chỉ có component `Player`. Truy vấn tất cả vị trí còn 1 kết quả từ đối tượng ở hàng `-2`. Đọc vị trí đã chuyển qua `player.grid_position.row`.

## Kiểm tra

Đã chạy ví dụ và biến thể với trường `grid_position` bằng Cargo ở chế độ offline, trong thư mục tạm có bản sao `Cargo.lock` của game. Kết quả trùng với mô tả. Bỏ `derive` cho `GridPosition` cho lỗi E0277 như dự kiến. Phạm vi kiểm tra là kết quả truy vấn trong terminal.

## Liên hệ

- [[Maps/Bevy foundations|Kiến thức nền Bevy]] định nghĩa entity, component và system trong phần mở đầu.
- [[Knowledge/Bevy/Query|Query]] khai báo dữ liệu cần truy cập. [[Knowledge/Bevy/With|With]] lọc theo sự có mặt của một kiểu component.
- [[Knowledge/Bevy/Bundle|Bundle]] giúp gắn nhiều component trong một lần tạo entity.
- [[Knowledge/Bevy/Transform|Transform]] ghi trạng thái trong cảnh. [[Knowledge/Bevy/Visibility|Visibility]] ghi chế độ ẩn, hiện.
- [[Knowledge/Rust/Option|Option]] biểu diễn một giá trị có thể vắng mặt bên trong kiểu chứa nó.
