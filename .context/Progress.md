# Tiến độ Arena Shooter

Theo dõi theo [Plan.md](Plan.md). Đánh dấu `[x]` khi đã hoàn thành và kiểm tra được kết quả; để `[ ]` khi chưa làm hoặc chưa xác nhận. Ghi bằng chứng, khó khăn và ngày thực tế vào nhật ký bên dưới. Ngày trong plan là thứ tự học, không phải ngày bắt buộc trên lịch.

## Tình trạng hiện tại — 27/11/2026

**Đã kiểm tra trong workspace:**

- [x] Có project Cargo `demo-game`, Rust edition 2024; `rustup`, `rustc` và `cargo` có sẵn.
- [x] Project khai báo Bevy `0.20.1`, bật `dynamic_linking` và có cấu hình tối ưu cho dev; `Cargo.lock` đang ghi Bevy `0.20.1`.
- [x] Có repo Bevy cục bộ trong `bevy/` để tham khảo examples. Repo đang ở nhánh `main`, chưa checkout tag tại commit hiện tại.
- [x] `src/main.rs` có ví dụ Bevy về plugin, entity/component, resource, query, system và timer.
- [x] Có `src/learn.rs` và tài liệu [Learn.md](Learn.md) để học Rust và đọc code hiện tại.
- [x] Có [Plan.md](Plan.md) và file theo dõi này.

**Ông xác nhận:** Đã hoàn thành tuần 1 (ngày 1–7). Các bài học và lần chạy ví dụ được ghi nhận theo xác nhận của ông; con chưa kiểm tra lại từng kết quả.

**Chưa xác nhận:**

- [ ] Các phần gameplay và bản release trong checklist demo.

Ghi chú: `bacon` chưa có trong `PATH` khi kiểm tra. Chưa chạy build hay mở cửa sổ trong lần lập file này. `version = "0.20.1"` là ràng buộc phiên bản Cargo, không phải ghim chính xác; examples trong repo Bevy cần đối chiếu với phiên bản đang dùng. Project hiện chưa có commit; việc commit/tag thực hiện theo chỉ dẫn của ông.

## Lộ trình 56 ngày

### Tuần 1 — Rust cơ bản và môi trường

- [x] **Ngày 1:** Cài/chạy Rust, học Rust Book chương 1–3; tự viết bảng cửu chương.
- [x] **Ngày 2:** Học ownership, borrowing, `String` và slice; giải thích được move.
- [x] **Ngày 3:** Học struct, enum, match, Option; viết chương trình nhỏ sử dụng chúng.
- [x] **Ngày 4:** Tìm hiểu Result, trait, closure, iterator; làm vài bài rustlings.
- [x] **Ngày 5:** Cấu hình Bevy và chạy cảnh 3D có hộp, sàn, đèn; kiểm tra thời gian build lại.
- [x] **Ngày 6:** Chạy và đọc examples 3D, ECS, input đúng phiên bản; giải thích entity và component của cube.
- [x] **Ngày 7:** Đệm/nghỉ, bù bài và tổng kết tuần 1.

### Tuần 2 — Camera và điều khiển FPS

- [ ] **Ngày 8:** Tạo cảnh với sàn, đèn, camera và `WorldPlugin`.
- [ ] **Ngày 9:** Làm cube xoay theo thời gian, độc lập FPS.
- [ ] **Ngày 10:** Tạo player, gắn camera và di chuyển WASD.
- [ ] **Ngày 11:** Nhìn bằng chuột, giới hạn pitch và khóa con trỏ.
- [ ] **Ngày 12:** Di chuyển theo hướng nhìn, giới hạn trong arena và dựng tường.
- [ ] **Ngày 13:** Thêm nhảy, trọng lực và nhả/khóa chuột.
- [ ] **Ngày 14:** Đệm, gom `PlayerPlugin` và xử lý warning.

### Tuần 3 — Vật phẩm, UI và va chạm

- [ ] **Ngày 15:** Mở rộng arena, thêm vật cản và tái sử dụng mesh/material.
- [ ] **Ngày 16:** Spawn coin ngẫu nhiên, cho coin xoay hoặc bồng bềnh.
- [ ] **Ngày 17:** Nhặt coin và tăng điểm.
- [ ] **Ngày 18:** Hiển thị điểm và tâm ngắm.
- [ ] **Ngày 19:** Tách logic nhặt và cộng điểm bằng event/message.
- [ ] **Ngày 20:** Xử lý va chạm player với vật cản.
- [ ] **Ngày 21:** Đệm, sửa lỗi và chơi thử nhặt coin.

### Tuần 4 — Enemy và máu

- [ ] **Ngày 22:** Spawn enemy cố định và thêm health.
- [ ] **Ngày 23:** Cho enemy đuổi theo player.
- [ ] **Ngày 24:** Hiểu và xử lý query conflict giữa player và enemy.
- [ ] **Ngày 25:** Spawn enemy theo timer và giới hạn số lượng.
- [ ] **Ngày 26:** Player nhận damage có cooldown; hiển thị máu.
- [ ] **Ngày 27:** Thử tách enemy khỏi nhau trong tối đa một giờ, hoặc quyết định bỏ.
- [ ] **Ngày 28:** Đệm; chơi thử né enemy, nhặt coin và kiểm tra máu về 0.

### Tuần 5 — Bắn súng

- [ ] **Ngày 29:** Xử lý input bắn và thêm súng đơn giản theo camera.
- [ ] **Ngày 30:** Ray cast từ camera và nhận diện entity trúng.
- [ ] **Ngày 31:** Gây damage, tiêu diệt enemy và cộng điểm; vật cản chặn đạn.
- [ ] **Ngày 32:** Thêm phản hồi khi bắn, trúng và cooldown bắn.
- [ ] **Ngày 33:** Làm đạn/nạp đạn hoặc quyết định bỏ qua.
- [ ] **Ngày 34:** Gom hằng số vào config và cân bằng gameplay.
- [ ] **Ngày 35:** Đệm; chơi thử vòng lặp di chuyển, bắn, quái, máu và điểm.

### Tuần 6 — Game state, wave và HUD

- [ ] **Ngày 36:** Tạo state Menu, Playing, Paused, GameOver và giới hạn system theo state.
- [ ] **Ngày 37:** Làm menu chính và nút Play.
- [ ] **Ngày 38:** Làm Game Over và chơi lại, reset sạch trạng thái trận.
- [ ] **Ngày 39:** Thêm wave với độ khó tăng dần; chơi qua ít nhất wave 3.
- [ ] **Ngày 40:** Hoàn thiện HUD và high score trong bộ nhớ.
- [ ] **Ngày 41:** Pause/resume, xử lý chuột và timer theo state.
- [ ] **Ngày 42:** Đệm; kiểm tra demo chơi được từ menu đến chơi lại.

### Tuần 7 — Asset và âm thanh

- [ ] **Ngày 43:** Load thử model glTF/GLB và chỉnh kích thước, hướng.
- [ ] **Ngày 44:** Thay hình enemy bằng model, giữ khả năng bắn trúng.
- [ ] **Ngày 45:** Thử animation trong tối đa ba tiếng hoặc quyết định bỏ.
- [ ] **Ngày 46:** Thêm prop/texture, ánh sáng và môi trường.
- [ ] **Ngày 47:** Thêm âm thanh cho hành động chính và nhạc nền.
- [ ] **Ngày 48:** Chỉnh UI và thêm hiệu ứng khi bị thương/giết enemy.
- [ ] **Ngày 49:** Đệm và cập nhật nguồn asset trong `CREDITS.md`.

### Tuần 8 — Hoàn thiện

- [ ] **Ngày 50:** Playtest, ghi và ưu tiên bug/UX.
- [ ] **Ngày 51:** Sửa lỗi nghiêm trọng và thử chơi liên tục 20 phút.
- [ ] **Ngày 52:** Thêm hướng dẫn điều khiển và cài đặt độ nhạy/âm lượng.
- [ ] **Ngày 53:** Build release, chạy thử độc lập cùng assets.
- [ ] **Ngày 54:** Đóng gói kèm hướng dẫn và credits; tùy chọn phát hành/quay demo.
- [ ] **Ngày 55:** Đệm hoặc làm thêm tính năng nếu còn thời gian.
- [ ] **Ngày 56:** Viết retrospective và chọn hướng tiếp theo.

## Checklist demo hoàn thành

- [ ] Menu → Play → vào trận.
- [ ] WASD, nhìn bằng chuột và nhảy.
- [ ] Bắn và tiêu diệt enemy.
- [ ] Enemy spawn theo wave, đuổi theo và gây damage.
- [ ] HUD hiển thị máu, điểm và wave.
- [ ] Game Over và chơi lại nhiều lần.
- [ ] Pause bằng Esc.
- [ ] Có âm thanh bắn, trúng và nhạc nền.
- [ ] Bản release chạy độc lập.
- [ ] `CREDITS.md` ghi nguồn asset.

## Nhật ký

### 27/11/2026 — Hoàn thành tuần 1

- Ông xác nhận đã hoàn thành ngày 1–7; các mục tương ứng trong checklist đã được đánh dấu.
- Tiếp theo: bắt đầu ngày 8, dựng cảnh 3D bằng `WorldPlugin`; đối chiếu examples với Bevy `0.20.1`.

### 27/11/2026 — Lập file theo dõi

- Đã làm: đối chiếu plan với các file và công cụ hiện có; ghi lại trạng thái kiểm tra được.
- Chưa xác nhận: tiến độ học thực tế và việc chạy các ví dụ/cửa sổ.
- Tiếp theo: học và tự kiểm tra Rust theo ngày 1; đối chiếu versions và chạy thử môi trường Bevy trước khi làm gameplay.

### Mẫu cập nhật

```text
Ngày thực tế / ngày trong plan:
- Đã làm và kết quả kiểm tra:
- Kiến thức mới:
- Vướng mắc hoặc quyết định bỏ qua:
- Việc tiếp theo:
```
