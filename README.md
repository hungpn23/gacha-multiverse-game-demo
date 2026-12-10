# Game project

Dự án đang được phát triển thành một game kiểu Crossy Road: người chơi nhảy qua các hàng chướng ngại để tiến xa nhất có thể. Game hiện có đường ray với tàu và đèn cảnh báo, cùng các địa hình và chướng ngại khác.

Khu vực chơi rộng 11 cột: cột giữa và 5 ô mỗi bên. Cây và đá phủ hai bên để chặn người chơi; các hàng mới tiếp tục được sinh khi đi về phía trước.

Chạy game từ thư mục gốc bằng `cargo run`.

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
│   ├── components.rs        # Player, ActiveHop, PendingHopDirection, RidingLog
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
└── debug/
    ├── mod.rs               # DebugPlugin
    └── systems.rs           # In vị trí để quan sát chuyển động
```
