---
type: map
tags:
  - domain/project
---
# Overview — Arena Shooter

## Mục tiêu và phạm vi

Tạo một demo bắn súng góc nhìn thứ nhất trong đấu trường 3D, chơi được từ menu → vào trận → game over → chơi lại. Ưu tiên một vòng chơi hoạt động; đồ họa có thể đơn giản. Các việc theo kết quả, tiêu chí hoàn thành và trạng thái nằm trong [[Board]].

Lõi dự kiến gồm điều khiển nhân vật, bắn, kẻ địch, máu và vòng chơi từ menu tới kết thúc. Các nội dung tùy chọn có thể được cắt khi cần; xem các thẻ mang tag `optional` trên board. Việc nghỉ và học theo nhịp cá nhân không bị ràng buộc bởi lịch ngày.

## Tiến độ đã ghi nhận

- Ngày 27/11/2026, ông xác nhận đã hoàn thành giai đoạn đầu của lộ trình cũ. Các bài và lần chạy được ghi nhận theo xác nhận của ông; chưa kiểm tra lại từng kết quả và không suy ra mức độ nắm từng kiến thức.
- Ứng dụng hiện tại là ví dụ chào hỏi; các phần gameplay và bản phát hành chưa được xác nhận hoàn thành. Xem [[Codebase/Overview/Hello application|Hello application]] để biết phạm vi đối chiếu code.
- Dự án khai báo Bevy 0.20.1. Khai báo phiên bản trong Cargo.toml là ràng buộc phiên bản, không phải ghim chính xác; kiểm tra lại phiên bản thực tế và examples tương ứng khi sử dụng.
- Tài liệu cũ ghi có `src/learn.rs`; khi đối chiếu ngày 28/11/2026 file này không có trong `src/`. [[Learn]] vẫn là tài liệu học hiện có.
- Những thông tin như công cụ cài đặt và nhánh repo tham khảo có thể thay đổi; cần kiểm tra lại trước khi dựa vào chúng.

## Cách làm việc

Khi mắc lỗi quá lâu, tìm ví dụ phù hợp với phiên bản đang dùng, trao đổi kèm lỗi đầy đủ, hoặc chọn giải pháp đơn giản để tiếp tục. Mỗi phần việc nên có kết quả có thể kiểm tra. Không tự commit hoặc tạo tag; làm theo chỉ dẫn hiện hành của ông.

Giới hạn phạm vi dự kiến: chưa đặt mục tiêu cho multiplayer, engine vật lý, shader tùy chỉnh hay hoạt ảnh phức tạp. Phần tùy chọn có thể được cân nhắc sau khi có vòng chơi cốt lõi.

## Tài nguyên

### 1.1. Học Rust & Bevy

| Nguồn                                                   | Dùng để làm gì                                                                  |
| ------------------------------------------------------- | ------------------------------------------------------------------------------- |
| https://doc.rust-lang.org/book/                         | Rust Book, đọc chương 1–6, 9, 10 (lướt), 13 (lướt)                              |
| https://github.com/rust-lang/rustlings                  | Bài tập nhỏ luyện cú pháp, làm vài bài ownership/enum                           |
| https://bevy.org/learn/quick-start/                     | Quick Start chính thức                                                          |
| https://github.com/bevyengine/bevy/tree/latest/examples | **Nguồn học chính**. Clone repo, checkout đúng tag, `cargo run --example <tên>` |
| https://docs.rs/bevy/0.20.0                             | API docs đúng version                                                           |
| https://bevy.org/learn/migration-guides/                | Đọc khi gặp code cũ không chạy (ví dụ 0.19 → 0.20)                              |
| https://bevy.org/assets/                                | Danh sách plugin/game/tài liệu cộng đồng                                        |
| Discord Bevy (link ở bevy.org) và r/bevy                | Hỏi khi kẹt                                                                     |
| https://dystroy.org/bacon                               | Tài liệu bacon (xem lỗi biên dịch liên tục)                                     |

Ví dụ trong `examples/` nên đọc: `3d/3d_scene`, `3d/3d_shapes`, `ecs/` (system param, query, event/message, timer), `input/`, `state/`, `ui/`, `audio/`, `3d/load_gltf`, và ví dụ về ray cast (`mesh_ray_cast`). Với camera góc nhìn thứ nhất, tìm trong `examples/camera/` các ví dụ về first person / free camera.

### 1.2. Model 3D (ưu tiên CC0, định dạng glTF/GLB)

| Nguồn                                                   | Có gì hợp với game này                                                                                                                                                                                                                   |
| ------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Kenney** — https://kenney.nl/assets (lọc category 3D) | CC0. Các pack 3D low-poly như _Mini Arena_, _Mini Characters_, _Mini Dungeon_, _Mini Forest_, _Platformer Kit_, _Factory Kit_, _Retro Medieval Kit_. Tải bundle All-in-1 trên https://kenney.itch.io/kenney-game-assets nếu muốn lấy hết |
| **Quaternius** — https://quaternius.com                 | CC0. _Ultimate Monsters Pack_ (50 quái, có animation, có glTF), _Sci-Fi Essentials Kit_ (robot enemy có animation, súng, props), toon shooter kit (nhân vật, quái, súng). Kiểm tra pack nào có định dạng glTF trước khi tải              |
| **OpenGameArt** — https://opengameart.org               | Lọc theo license **CC0**. Giấy phép khác nhau theo từng file                                                                                                                                                                             |
| **KayKit** (tìm trên itch.io)                           | Low-poly CC0, nhiều kit nhân vật/dungeon                                                                                                                                                                                                 |

Lưu ý khi dùng model:

- Chọn `.glb` hoặc `.gltf`, đừng dùng `.fbx`/`.blend` (Bevy không load trực tiếp).
- Model sai scale/hướng là chuyện thường. Chỉnh bằng `Transform::from_scale` và xoay root.
- Trước khi load model, hãy chạy thử trong ví dụ `load_gltf` của Bevy với chính file đó.

### 1.3. Texture (cho sàn, tường)

- **Poly Haven** — https://polyhaven.com/textures (CC0)
- **ambientCG** — https://ambientcg.com (CC0)
- Chọn độ phân giải 1K là đủ. Sàn lát gạch lặp (tiling) cần set sampler repeat, xem docs của `Image`/`ImageSampler`.

### 1.4. Âm thanh (SFX và nhạc)

| Nguồn                                                             | Hợp với game này                                                                                                                                                   |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Kenney Audio** — trang pack trên https://kenney.nl/assets (CC0) | _Impact Sounds_ (trúng đạn, va chạm), _Sci-fi Sounds_ (laser, súng), _Digital Audio_, _RPG Audio_ (50 hiệu ứng), _Interface Sounds_ + _UI Audio_ (click nút, menu) |
| **OpenGameArt** — lọc type Sound Effect/Music, license CC0        | _Combat Sound Effects Pack_ (150 hiệu ứng, 26 cái ranged), _The Free Firearm Sound Library_, _Q009's weapon sounds_, _Bangs_                                       |
| **Freesound** — https://freesound.org                             | Kho lớn, nhưng **license từng file khác nhau** (CC0 / CC-BY / ...). Chỉ lấy CC0 cho đỡ phải ghi credit, đọc kỹ trang từng file                                     |

Lưu ý khi dùng âm thanh:

- Ưu tiên `.ogg` (Bevy hỗ trợ sẵn). `.wav`/`.mp3`/`.flac` có thể cần bật feature tương ứng của Bevy, kiểm tra docs.
- Nhạc nền nên dùng file loop ngắn, tìm trên OpenGameArt (lọc CC0). Kenney có pack _Music Jingles_ (chỉ là đoạn ngắn).
- Giữ 1 file `CREDITS.md` ghi nguồn từng asset, dù CC0 không bắt buộc. Với file CC-BY thì **bắt buộc**.

### 1.5. Font

- Kenney có pack _Fonts_ (CC0), tải về dùng cho UI. Cần file `.ttf`/`.otf`.

---

## Cấu trúc project dự kiến

```
demo-game/
├─ Cargo.toml
├─ CREDITS.md
├─ assets/
│  ├─ models/    (.glb)
│  ├─ audio/     (.ogg)
│  ├─ textures/
│  └─ fonts/
└─ src/
   ├─ main.rs      // App, DefaultPlugins, add các plugin con
   ├─ state.rs     // enum GameState: Menu, Playing, Paused, GameOver
   ├─ player.rs    // PlayerPlugin: di chuyển, camera, health
   ├─ enemy.rs     // EnemyPlugin: spawn, đuổi theo, damage
   ├─ weapon.rs    // WeaponPlugin: bắn, raycast, cooldown
   ├─ world.rs     // sàn, tường, ánh sáng, vật cản
   ├─ pickup.rs    // coin/vật phẩm
   ├─ ui.rs        // HUD, menu, game over
   ├─ audio.rs     // phát âm thanh theo event
   └─ config.rs    // hằng số cân bằng (tốc độ, máu, fire rate...)
```

Mỗi file (trừ `main`, `config`) là **một `Plugin`**. Đây là cách tổ chức giống module của NestJS.

### Cargo.toml (khung tham khảo, không phải cấu hình hiện tại)

```toml
[dependencies]
bevy = "0.20"          # hoặc "=0.20.0" để ghim chặt
# rand: thêm bằng `cargo add rand`

# Giúp bản debug chạy mượt hơn nhiều
[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3

[profile.release]
lto = "thin"
codegen-units = 1
strip = true
```

- Kế hoạch cũ gợi ý chỉ bật dynamic linking khi chạy dev. Cấu hình hiện tại bật feature này trực tiếp trong `Cargo.toml`, vì vậy cần đối chiếu và điều chỉnh cách build release trước khi đóng gói.
- Repo Bevy có file `.cargo/config_fast_builds.toml` (cấu hình linker nhanh). Xem và copy nếu muốn build nhanh hơn.
- Linux: cần cài thư viện hệ thống (alsa, udev, wayland/x11...). Xem mục _Linux dependencies_ trong docs/setup của Bevy.
- Công cụ: `rustup update` (Bevy yêu cầu Rust mới), `bacon` (xem lỗi), tùy chọn `cargo watch -x run`.

---

## Những cái bẫy hay gặp

| Triệu chứng                      | Nguyên nhân thường gặp                                                            |
| -------------------------------- | --------------------------------------------------------------------------------- |
| Màn hình đen                     | Thiếu camera hoặc thiếu đèn; vật thể ở sau camera                                 |
| Model hiện quá to/nhỏ/lệch       | Scale/hướng khác chuẩn; chỉnh `Transform` ở root                                  |
| Model không load                 | Sai đường dẫn (phải tính từ `assets/`), sai định dạng (dùng `.glb`)               |
| Lỗi query conflict lúc chạy      | 2 `Query` cùng `&mut Transform`; thêm `With<>`/`Without<>` để tách                |
| Chuột quay giật/kẹt              | Chưa khóa cursor, hoặc dùng vị trí con trỏ thay vì delta chuyển động              |
| Bắn không trúng                  | Mesh enemy không có trong ray cast; bị bắn trúng mesh con thay vì root            |
| Code từ tutorial không biên dịch | Tutorial khác version Bevy. Tra migration guide hoặc `examples/` đúng tag         |
| Âm thanh không phát              | Định dạng chưa bật feature, hoặc sai đường dẫn                                    |
| Build chậm                       | Thiếu `opt-level` cho dev profile, hoặc chưa bật `dynamic_linking` / linker nhanh |
| Bản release thiếu asset          | Quên copy thư mục `assets/` cạnh file exe                                         |

---

## Nhật ký

### 27/11/2026 — Hoàn thành tuần 1

- Ông xác nhận đã hoàn thành ngày 1–7; các mục tương ứng trong checklist đã được đánh dấu.
- Tiếp theo: bắt đầu ngày 8, dựng cảnh 3D bằng `WorldPlugin`; đối chiếu examples với Bevy `0.20.1`.

### 27/11/2026 — Lập file theo dõi

- Đã làm: đối chiếu plan với các file và công cụ hiện có; ghi lại trạng thái kiểm tra được.
- Chưa xác nhận: tiến độ học thực tế và việc chạy các ví dụ/cửa sổ.
- Tiếp theo: học và tự kiểm tra Rust theo ngày 1; đối chiếu versions và chạy thử môi trường Bevy trước khi làm gameplay.

### Mẫu nhật ký

```text
Ngày thực tế / ngày trong plan:
- Đã làm và kết quả kiểm tra:
- Kiến thức mới:
- Vướng mắc hoặc quyết định bỏ qua:
- Việc tiếp theo:
```
