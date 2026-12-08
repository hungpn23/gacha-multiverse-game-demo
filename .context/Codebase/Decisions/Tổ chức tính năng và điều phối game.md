---
type: decision
verified_at: 2026-12-08
source_paths:
  - Cargo.toml
  - src/main.rs
  - src/player/mod.rs
  - legacy-src/config.rs
  - legacy-src/camera.rs
  - legacy-src/player.rs
  - legacy-src/scene/mod.rs
  - legacy-src/scene/generation.rs
  - legacy-src/scene/traffic.rs
  - legacy-src/scene/river.rs
  - legacy-src/game/mod.rs
  - legacy-src/game/score.rs
  - legacy-src/game/screens.rs
tags:
  - domain/project
  - domain/bevy
---

# Tổ chức tính năng và điều phối game

Bản viết lại chia thư mục theo tính năng. Mỗi tính năng tự đăng ký system qua plugin của nó. `main.rs` lắp các plugin, còn `GamePlugin` điều phối trạng thái và thứ tự chạy giữa các tính năng.

Cây dưới đây là thiết kế đích. Khi đối chiếu với Bevy 0.20.1, `src/main.rs` mới khởi động ứng dụng và `src/player/` mới có bộ khung. `legacy-src/` là nguồn tham khảo cho hành vi đang được viết lại. Phạm vi kiểm tra của note là đối chiếu mã nguồn và cấu trúc.

## Cây thư mục

```text
src/
├── main.rs                  # Đăng ký các plugin của ứng dụng
├── game/
│   ├── mod.rs               # GamePlugin
│   ├── state.rs             # GameState
│   ├── schedule.rs          # PlaySet và các ràng buộc thứ tự
│   └── flow.rs              # RunRequest và system chuyển trạng thái
├── camera/
│   ├── mod.rs               # CameraPlugin và CameraRig
│   ├── systems.rs           # Tạo camera và bám theo nhân vật
│   └── config.rs            # Góc nhìn, tầm nhìn, tốc độ bám và tự cuộn
├── player/
│   ├── mod.rs               # PlayerPlugin
│   ├── components.rs        # Player, GridPosition, RidingLog
│   ├── systems.rs           # Tạo nhân vật, xử lý nhảy và reset
│   └── config.rs            # Thời gian, độ cao và hiệu ứng khi đáp
├── world/
│   ├── mod.rs               # WorldPlugin
│   ├── generation.rs        # Sinh và dọn các hàng
│   ├── traffic.rs           # Xe, tàu, đèn và va chạm
│   ├── river.rs             # Gỗ trôi, nhân vật đứng trên gỗ và rơi nước
│   ├── movement.rs          # Chuyển động quay vòng dùng chung cho xe và gỗ
│   └── config.rs            # Seed, kích thước hàng, mật độ và thông số chướng ngại
├── ui/
│   ├── mod.rs               # UiPlugin
│   ├── screens.rs           # Menu và màn kết thúc
│   └── hud.rs               # Hiển thị điểm và coin
└── debug.rs                 # DebugPlugin, đăng ký khi cần quan sát
```

Thêm từng file ở mốc cần đến nó. `camera/` có cùng cách tổ chức `mod.rs` và `systems.rs` như `player/`.

## Phạm vi của system và cấu hình

- Khai báo từng system bằng `pub(super) fn` trong file của tính năng. Ví dụ `PlayerPlugin::build` trong `player/mod.rs` đăng ký trực tiếp bằng `app.add_systems(Update, systems::move_player)`. Lời gọi này đăng ký hàm lúc lắp app, rồi Bevy thực thi hàm khi chạy `Update`. Phạm vi truy cập giới hạn ở module cha `player` và các module con của nó. Hàm phụ dùng riêng trong một module để `fn`. [[Knowledge/Rust/pub(super)|Phạm vi pub(super)]] · [[Knowledge/Bevy/Update|Update]]
- Đặt `config.rs` trong feature sở hữu thông số. `camera/config.rs` giữ góc và tốc độ bám, `player/config.rs` giữ thông số cú nhảy, `world/config.rs` giữ cấu hình sinh hàng, xe và gỗ. Feature chỉ thêm file này khi có thông số để đặt vào. Vị trí theo feature thay cho quy ước file cấu hình chung trong yêu cầu ban đầu. [[Requirements#8. Cách làm việc|Yêu cầu ban đầu]]
- Giữ một nguồn cho mỗi thông số dùng chung. Ví dụ nếu camera cần biết biên ngang của thế giới, lấy giới hạn từ dữ liệu mà `world` cung cấp. Cách này giữ cả quy tắc sinh hàng và giới hạn camera dùng cùng giá trị.
- Đặt `Resource` cạnh tính năng sở hữu nó, như `CameraRig` ở `camera`. Đặt `Bundle` cạnh nơi tạo đối tượng, như `PlayerBundle` trong `player`. Chỉ công khai kiểu hoặc phần dữ liệu mà feature khác cần đọc. [[Maps/Bevy foundations#Kiến thức nền Bevy|Plugin và Resource]] · [[Knowledge/Bevy/Bundle|Bundle]]

## Phối hợp giữa các plugin

**Đọc dữ liệu** khi cần biết trạng thái hiện tại. Camera đọc vị trí của nhân vật qua `Transform` và dùng tọa độ ô khi cần biết tiến độ theo hàng. System tính điểm chỉ cần hàng của `GridPosition`. [[Knowledge/Bevy/Transform|Transform]] · [[Knowledge/Bevy/Query|Query]]

**Dùng `SystemSet`** khi cần ràng buộc thứ tự trong một schedule. Mỗi plugin gắn system của mình vào nhóm bằng `.in_set(...)`. `GamePlugin` cấu hình nhóm và điều kiện `Playing`. Thứ tự đăng ký plugin phục vụ việc lắp ứng dụng, còn thứ tự chạy trong `Update` được khai báo qua các nhóm. [[Knowledge/Bevy/SystemSet|SystemSet]] · [[Knowledge/Bevy/Update|Update]]

- `Movement` cập nhật cú nhảy và vị trí của xe, tàu, gỗ.
- `Carry` chạy sau `Movement` để gỗ có vị trí mới rồi mới đẩy nhân vật.
- `Camera` chạy sau `Carry` để bám vị trí mới của nhân vật.
- Kiểm tra va chạm xe và tàu chạy sau khi nhân vật và phương tiện đã cập nhật. Phần dọn hàng dựa vào mốc camera đọc mốc sau khi camera đã cập nhật.

**Dùng `Message`** khi báo một việc hoặc gửi yêu cầu. UI gửi `RunRequest::Start` khi bấm Start hoặc Chơi lại. Phần phát hiện thua gửi `RunRequest::End`. Một nút có thể dùng `Event` để nhận thao tác rồi gửi `Message` cho `GamePlugin`. Từ Bevy 0.17, API sự kiện có hàng đợi mang tên `Message`. `Event` kích hoạt observer. [[Knowledge/Bevy/Message|Message]] · [[Knowledge/Bevy/Event|Event]]

## Ai điều phối trạng thái

- `GamePlugin` khởi tạo `GameState` gồm `Menu`, `Playing`, `GameOver`. Một system trong `game/flow.rs` xét yêu cầu và ghi `NextState<GameState>`. `Start` hợp lệ ở `Menu` hoặc `GameOver`, còn `End` hợp lệ khi đang `Playing`.
- Từng tính năng tự đăng ký việc cần làm khi vào hoặc rời trạng thái. Chẳng hạn player và world chuẩn bị lượt mới ở `OnEnter(Playing)`, còn UI dựng màn kết thúc ở `OnEnter(GameOver)`.
- Nếu tiếp tục kiểm tra mép màn hình ở `PostUpdate` như bản cũ, đặt system chốt `RunRequest` sau bước kiểm tra đó. Nhờ vậy nó đọc được cả báo thua từ va chạm trong `Update` và báo thua từ camera trong `PostUpdate`. Bevy áp dụng yêu cầu chuyển trạng thái đã chốt ở đầu lượt cập nhật kế tiếp theo lịch mặc định. [[Knowledge/Bevy/Game state|Game state]]

## Dữ liệu của nhân vật và chuyển động dùng chung

- **`GridPosition`** giữ ô logic trên cùng entity với `Player` và `Transform`. Đây là phần đầu tiên đáng tách khi nối camera, điểm hoặc sinh hàng. Khi nhảy từ hàng `-3` tới `-4`, `Transform` đổi liên tục, còn `GridPosition` đổi sang `-4` lúc đáp.
- **`active_hop` và `pending_hop_direction`** nằm trong phần dữ liệu nhảy nội bộ của player. `ActiveHop` giữ điểm đầu, điểm cuối, ô đích và thời gian của cú hiện tại. Lệnh chờ thuộc dữ liệu của player và tồn tại đủ lâu để dùng cho cú kế tiếp.
- **`RidingLog`** là component riêng trên nhân vật và giữ ID của khúc gỗ đang chở. Phần sông gắn hoặc cập nhật nó khi tìm được gỗ đỡ nhân vật. Player gỡ nó khi cú nhảy được chấp nhận. Khi mất chỗ đứng hoặc reset trên cùng entity, gỡ liên kết cũ. Nhánh kiểm tra mép ngang đọc `Option<&RidingLog>`, còn nhánh kiểm tra mép dưới áp dụng cho mọi nhân vật. Xếp system đọc sau system gắn hoặc gỡ bằng `Commands` nếu cần thấy thay đổi trong cùng schedule. [[Knowledge/Bevy/Component design|Thiết kế component]] · [[Knowledge/Bevy/Commands|Khi nào thay đổi được áp dụng]]
- **`WrapMovement { speed_x, half_width }`** mô tả xe chạy và gỗ trôi theo trục X rồi xuất hiện lại ở mép đối diện. `WorldPlugin` đăng ký system dùng chung từ `world/movement.rs`. Phần chở nhân vật đọc tốc độ gỗ từ chính component đó. Tàu chạy riêng theo chu kỳ chờ, nháy đèn và chạy qua, đồng thời vẫn có thể dùng dữ liệu va chạm `Vehicle` cùng xe. Nếu sau này `TrafficPlugin` và `RiverPlugin` cần được lắp độc lập, tách `WrapMovementPlugin` và đăng ký nó một lần ở `main.rs`.

## Thứ tự làm từng mốc

1. **Camera tĩnh.** Chạy `cargo run` thấy góc nhìn trực giao chếch từ trên, vài hàng sàn và một khối đánh dấu điểm xuất phát. [[Knowledge/Bevy/OrthographicProjection|OrthographicProjection]]
2. **Player.** Đưa nhân vật vào cảnh. Mốc di chuyển đạt khi bấm một phím thì nhân vật nhảy đúng một ô và đáp đúng chỗ.
3. **Camera bám theo.** Kiểm tra camera đọc được vị trí mới sau khi nhân vật di chuyển.
4. **Nối từng phần gameplay.** Thêm trạng thái khi nối menu. Đưa xe, tàu, sông và các nhóm thứ tự vào những mốc có hành vi tương ứng để kiểm tra trực tiếp.

Bật `DebugPlugin` ở mốc có thông tin cụ thể cần quan sát, chẳng hạn ô đích và ô thực tế khi nghi nhân vật đáp lệch. [[Knowledge/Bevy/DebugPlugin|DebugPlugin]]
