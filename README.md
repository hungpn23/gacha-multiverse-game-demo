# Game project

Crossy Run là game đi theo từng ô qua đường, đường ray và sông để tiến xa nhất có thể. Bản trong `legacy-src/` là mốc hành vi cho việc viết lại toàn bộ game trong `src/`. Mục tiêu là giữ nguyên lối chơi và tổ chức code dễ đọc, dễ sửa, dễ mở rộng.

Chạy `cargo run` từ thư mục gốc để mở bản `src/`. Bản này đang trong quá trình chuyển đổi. Board và Requirements ghi phạm vi và các bước kiểm tra với bản cũ.

## Tài liệu dự án

- [Yêu cầu chi tiết](.context/Requirements.md)
- [Board công việc](.context/Board/Board.base)

## Cây thư mục đích

`src/` là bản viết lại. Các file dưới đây được bổ sung theo mốc cần dùng. `legacy-src/` giữ mã bản cũ để đối chiếu hành vi.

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
│   ├── components.rs        # Player (movement, pending_movement_direction), RidingLog
│   ├── systems.rs           # Tạo nhân vật, xử lý di chuyển và reset
│   └── config.rs            # Thời lượng, độ cao và hiệu ứng khi đến ô đích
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
└── debug/
    ├── mod.rs               # DebugPlugin
    └── systems.rs           # In vị trí để quan sát chuyển động
```
