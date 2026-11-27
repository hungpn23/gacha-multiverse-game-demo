# Kế hoạch 8 tuần: Arena Shooter 3D góc nhìn thứ nhất bằng Rust + Bevy

> Mục tiêu: ra được **1 demo chơi được** (menu → chơi → game over → chơi lại). Đồ họa xấu không quan trọng.
> Quỹ thời gian: 56 ngày × ~3 tiếng/ngày. Mỗi tuần có 1 ngày đệm (ngày thứ 7) để bù bài bị trễ, dọn code, nghỉ.
> Nếu bạn không học được mỗi ngày, cứ **dời lịch**, đừng cố nhồi 2 ngày vào 1.

---

## 0. Quy ước trước khi bắt đầu

### Phiên bản

- Bản Bevy mới nhất tại thời điểm viết (26/11/2026) là **0.20** (ra ngày 08/10/2026). Plan này khuyên ghim **0.20**.
- Bevy đổi API gần như mỗi bản. Quy tắc sống còn:
  1. Ghim version trong `Cargo.toml`.
  2. **Nguồn sự thật là thư mục `examples/` của đúng tag** (`git checkout v0.20.0` trong repo Bevy) và docs.rs đúng version.
  3. Tutorial/blog/video cũ hơn 1 năm thì chỉ lấy ý tưởng, đừng copy code.
  4. Code trong plan này chỉ nêu **khái niệm và tên type**. Cú pháp cụ thể phải đối chiếu với examples.
- Bevy 0.19/0.20 có hệ thống scene mới tên **BSN**. Bạn **không cần học BSN** cho dự án này, cứ spawn bằng code như các ví dụ cơ bản.

### Quy tắc làm việc

- **Quy tắc 30 phút**: kẹt một lỗi quá 30 phút thì (a) tìm ví dụ gần nhất trong `examples/`, (b) hỏi Discord/Reddit/AI kèm đoạn code + lỗi đầy đủ, (c) làm tạm cách đơn giản hơn rồi đi tiếp.
- **Commit git cuối mỗi ngày** (chỉ cần chạy được). Tag `day-NN` ở cuối mỗi tuần.
- **Mỗi ngày kết thúc bằng thứ chạy được**, dù xấu.
- Không tối ưu, không viết code "đẹp" trước tuần 8.
- Không đụng: engine vật lý, multiplayer, animation phức tạp, hot patching, BSN, shader tùy chỉnh.

### Phép so sánh nhanh TS → Rust (cho người quen NestJS)

| TypeScript             | Rust                                         |
| ---------------------- | -------------------------------------------- |
| `const` / `let`        | `let` (bất biến) / `let mut`                 |
| `interface` / `class`  | `struct` + `impl` + `trait`                  |
| `null` / `undefined`   | `Option<T>` (`Some` / `None`)                |
| `throw` / `try-catch`  | `Result<T, E>` + toán tử `?`                 |
| `array.map().filter()` | iterator: `.iter().map().filter().collect()` |
| `npm` / `package.json` | `cargo` / `Cargo.toml`                       |
| Module + DI của NestJS | `mod` + Plugin của Bevy                      |
| Garbage collector      | Ownership + borrow checker (phần lạ nhất)    |

---

## 1. Tài nguyên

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

## 2. Cấu trúc project dự kiến

```
arena/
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

### Cargo.toml (khung tham khảo)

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

- Chạy dev: `cargo run --features bevy/dynamic_linking` (**không** dùng khi build release/đóng gói).
- Repo Bevy có file `.cargo/config_fast_builds.toml` (cấu hình linker nhanh). Xem và copy nếu muốn build nhanh hơn.
- Linux: cần cài thư viện hệ thống (alsa, udev, wayland/x11...). Xem mục _Linux dependencies_ trong docs/setup của Bevy.
- Công cụ: `rustup update` (Bevy yêu cầu Rust mới), `bacon` (xem lỗi), tùy chọn `cargo watch -x run`.

---

## 3. Lộ trình từng ngày

Mỗi ngày có: **việc cần làm**, **khái niệm học được**, **xong khi**.

---

### TUẦN 1 — Rust cơ bản + dựng môi trường

**Ngày 1 — Cài đặt & Rust căn bản**

- Cài `rustup`, `cargo new hello`, chạy `cargo run`. Đọc Rust Book ch.1–3 (biến, kiểu dữ liệu, hàm, `if`/`loop`/`for`).
- Học: `let` vs `let mut`, kiểu số, tuple, array, `println!`.
- Xong khi: viết được chương trình in bảng cửu chương.

**Ngày 2 — Ownership & borrowing**

- Rust Book ch.4. Đọc chậm, gõ lại từng ví dụ, cố tình gây lỗi borrow rồi đọc thông báo lỗi.
- Học: move, `&`, `&mut`, `String` vs `&str`, slice.
- Xong khi: giải thích được vì sao `let a = b;` làm `b` không dùng được nữa (với `String`).

**Ngày 3 — struct, enum, match, Option**

- Rust Book ch.5–6. Viết `struct Player { hp: i32, speed: f32 }` có `impl` và 1 `enum GameState` + `match`.
- Học: `struct`, `impl`, `enum`, `match`, `Option`, `if let`.
- Xong khi: có chương trình nhỏ dùng struct + enum + Option.

**Ngày 4 — Result, trait, closure, iterator (lướt)**

- Rust Book ch.9 (Result, `?`), ch.10 (generics + trait, đọc lướt), ch.13 (closure, iterator, đọc lướt). Làm vài bài rustlings về ownership/enum.
- Học: `Result`, `?`, `#[derive(...)]`, `impl Trait`, `.iter().map().collect()`.
- Xong khi: đọc hiểu được `#[derive(Debug, Clone)]` và một chuỗi iterator đơn giản.

**Ngày 5 — Cài Bevy và chạy cửa sổ đầu tiên**

- `cargo new arena`, thêm Bevy (ghim 0.20), cấu hình `[profile.dev]`, bật `dynamic_linking`, cài `bacon`. Copy ví dụ `3d_scene` của đúng tag vào `main.rs`. Build lần đầu (sẽ lâu, bình thường).
- Học: cấu trúc `App::new().add_plugins(DefaultPlugins).add_systems(...).run()`.
- Xong khi: thấy cửa sổ có hộp, sàn, đèn. Build lần 2 chỉ còn vài giây.

**Ngày 6 — Đọc examples, nắm ECS theo cách Bevy**

- Clone repo Bevy, checkout tag 0.20.0, chạy `3d_scene`, `3d_shapes`, 1 ví dụ trong `ecs/`, 1 ví dụ trong `input/`. Đọc code, không cần hiểu hết.
- Học (ý niệm): Entity = ID, Component = struct dữ liệu, System = hàm, Resource = dữ liệu toàn cục, Query = truy vấn component.
- Xong khi: vẽ được ra giấy (hoặc nói được) "cube trong ví dụ gồm những component nào".

**Ngày 7 — Đệm / nghỉ**

- Bù bài bị trễ. Làm tiếp rustlings. Commit + tag `week-1`.

---

### TUẦN 2 — Project 1 & 2: Cube xoay, camera, điều khiển FPS

**Ngày 8 — Cấu trúc app, sàn, đèn, camera**

- Tách `world.rs` thành `WorldPlugin` (sàn `Plane3d`, đèn, vài hộp). Camera tạm đặt cố định.
- Học: `Plugin` trait, `Startup`, `Commands`, `Assets<Mesh>`, `Assets<StandardMaterial>`.
- Xong khi: `main.rs` chỉ còn `add_plugins(WorldPlugin)` mà cảnh vẫn hiện.

**Ngày 9 — Cube xoay**

- Thêm component marker `Spin`. System dùng `Query<&mut Transform, With<Spin>>` và `Res<Time>` để xoay.
- Học: `Component`, `Query`, `With<>`, `Res<Time>`, `delta_secs`, `Update` schedule.
- Xong khi: cube xoay mượt, tốc độ không phụ thuộc FPS.

**Ngày 10 — Entity Player + di chuyển WASD**

- Spawn entity `Player` (marker + `Transform`). Đọc `ButtonInput<KeyCode>` để di chuyển trên mặt phẳng. Camera gắn làm con của Player.
- Học: `Res<ButtonInput<KeyCode>>`, `Vec3`, hierarchy cha–con, `const SPEED`.
- Xong khi: bấm WASD thấy cảnh dịch chuyển.

**Ngày 11 — Nhìn bằng chuột**

- Đọc chuyển động chuột (accumulated mouse motion), xoay **yaw** trên entity Player và **pitch** trên Camera, kẹp pitch trong khoảng ±89°. Khóa/ẩn con trỏ chuột.
- Học: `Quat`, `EulerRot`, `clamp`, quản lý cursor của `Window`, khác biệt yaw/pitch.
- Xong khi: nhìn quanh 360° ngang, dọc không lật ngược.

**Ngày 12 — Di chuyển theo hướng nhìn + giới hạn arena**

- Dùng `transform.forward()` / `right()` bỏ thành phần y, chuẩn hóa vector (đi chéo không nhanh hơn). Kẹp vị trí trong ô vuông arena. Dựng 4 bức tường bằng `Cuboid` làm trang trí.
- Học: vector toán cơ bản, `normalize_or_zero`, `clamp`.
- Xong khi: đi mọi hướng đúng với hướng nhìn, không ra khỏi arena.

**Ngày 13 — Nhảy, trọng lực, Esc nhả chuột**

- Component `Velocity`, trọng lực đơn giản, nhảy bằng Space, chạm sàn (y ≤ 0) thì dừng. Esc nhả chuột, click lại thì khóa.
- Học: lưu trạng thái trong component, thứ tự system (`.chain()` nếu cần).
- Xong khi: nhảy mượt, không bay xuyên sàn.

**Ngày 14 — Đệm / refactor**

- Gom code thành `PlayerPlugin`. Dọn warning bằng `bacon`. Commit + tag `week-2`.

---

### TUẦN 3 — Project 3: Thu thập vật phẩm + UI + va chạm cơ bản

**Ngày 15 — Map**

- Mở rộng `WorldPlugin`: sàn lớn, tường biên, 6–10 hộp vật cản đặt cố định (đủ để sau này làm chỗ nấp). Đặt màu khác nhau để dễ nhìn.
- Học: tái sử dụng `Handle<Mesh>` / `Handle<StandardMaterial>` (không tạo mới mỗi lần).
- Xong khi: arena nhìn ra dáng một đấu trường.

**Ngày 16 — Spawn coin**

- Thêm crate `rand`. Spawn 10 coin (khối vàng) ở vị trí ngẫu nhiên trong arena. Coin xoay/bồng bềnh bằng sin theo thời gian.
- Học: `cargo add`, `rand::Rng`, vòng `for`, marker `Coin`.
- Xong khi: coin xuất hiện ngẫu nhiên mỗi lần chạy.

**Ngày 17 — Nhặt coin + điểm**

- `Resource` `Score(u32)`. System so khoảng cách Player–Coin, đủ gần thì `despawn` và cộng điểm.
- Học: `ResMut`, `Commands::despawn`, `Query` có `Entity`, `distance`, `Query` lồng nhau (`Query<&Transform, With<Player>>` + `Query<(Entity, &Transform), With<Coin>>`).
- Xong khi: nhặt coin thì coin biến mất, điểm tăng (xem bằng `info!`).

**Ngày 18 — UI điểm + tâm ngắm**

- Hiển thị điểm bằng UI text, cập nhật khi `Score` đổi. Vẽ tâm ngắm giữa màn hình bằng một `Node` nhỏ.
- Học: UI `Node`, `Text`, `resource.is_changed()`, system chạy có điều kiện.
- Xong khi: thấy "Score: N" cập nhật và dấu chấm tâm ngắm.

**Ngày 19 — Event/Message và tách logic**

- Phát event `CoinCollected` khi nhặt; hệ thống điểm lắng nghe event thay vì chạm trực tiếp. (Tên API cho event đã đổi qua các bản, xem ví dụ `ecs/` đúng tag.)
- Học: event/message writer–reader, decoupling system.
- Xong khi: logic nhặt, tính điểm, và sau này phát âm thanh, tách rời nhau.

**Ngày 20 — Va chạm với vật cản**

- Tự làm: coi Player là hình tròn trên mặt phẳng XZ, vật cản là hình chữ nhật (AABB). Nếu giao nhau thì đẩy Player ra ngoài.
- Học: toán AABB vs circle, `Vec2`/`Vec3`, tách hàm thuần (`fn push_out(...) -> Vec3`).
- Xong khi: không đi xuyên các hộp vật cản.

**Ngày 21 — Đệm**

- Fix bug, commit + tag `week-3`. Chơi thử: chạy quanh nhặt hết coin chưa?

---

### TUẦN 4 — Project 4: Kẻ thù đuổi theo + máu

**Ngày 22 — Enemy cố định + Health**

- `Enemy` marker, `Health(f32)`. Spawn 1 cube đỏ. Viết hàm tiện ích spawn enemy để dùng lại.
- Học: `#[derive(Component)]`, bundle bằng tuple, hàm helper nhận `&mut Commands`.
- Xong khi: có 1 cube đỏ đứng yên trong arena.

**Ngày 23 — Enemy đuổi theo**

- Hướng = (vị trí Player − vị trí Enemy), bỏ y, chuẩn hóa, nhân tốc độ. Quay mặt về Player.
- Học: `Transform::look_at` / `looking_at`, vector hướng.
- Xong khi: enemy chạy về phía bạn.

**Ngày 24 — Query nhiều loại entity**

- Lấy Player và Enemy trong cùng 1 system. Gặp lỗi conflict query, học cách dùng `Without<Player>`/`With<Enemy>` để tách.
- Học: vì sao 2 `Query` cùng truy cập `&mut Transform` bị cấm, và `Without<>` giải quyết thế nào. Đây là **bài học borrow checker quan trọng nhất của Bevy**.
- Xong khi: hiểu và sửa được lỗi query conflict mà không copy-paste mù.

**Ngày 25 — Spawn theo Timer**

- `Timer` lặp (resource hoặc component), mỗi N giây spawn 1 enemy ở rìa arena (vị trí ngẫu nhiên trên cạnh). Giới hạn số enemy tối đa.
- Học: `Timer`, `TimerMode::Repeating`, `.tick(time.delta())`, `.just_finished()`, đếm bằng `Query::iter().count()`.
- Xong khi: enemy xuất hiện đều đặn, không vượt giới hạn.

**Ngày 26 — Player Health + chịu damage**

- `Health` cho Player. Enemy chạm Player → trừ máu, kèm **cooldown** (không trừ mỗi frame). Hiển thị thanh/số máu trên UI.
- Học: cooldown bằng Timer trong component, UI thanh máu (độ rộng `Node` theo %).
- Xong khi: bị quái chạm thì mất máu có nhịp, UI cập nhật.

**Ngày 27 — Tách enemy khỏi nhau + dọn dẹp**

- Đơn giản: đẩy nhau ra khi quá gần (so khoảng cách giữa cặp enemy), hoặc chấp nhận chúng chồng nhau nếu rắc rối. Time-box 1 giờ, nếu chưa xong thì bỏ.
- Học: vòng lặp 2 tầng, `iter_combinations_mut` (nếu thích), biết khi nào dừng tối ưu.
- Xong khi: đàn quái nhìn không còn dính thành một cục (hoặc bạn quyết định bỏ).

**Ngày 28 — Đệm**

- Tag `week-4`. Chơi thử: né quái và nhặt coin, có thể thua (máu về 0, tạm thời chỉ log "dead").

---

### TUẦN 5 — Project 5: Bắn súng

**Ngày 29 — Input bắn + viewmodel súng**

- Click chuột trái phát event `Shoot`. Thêm "súng" là khối hộp dài làm con của Camera, đặt lệch phải-dưới.
- Học: `ButtonInput<MouseButton>`, `just_pressed`, hierarchy.
- Xong khi: có cây súng khối hộp theo camera, click phát event (log).

**Ngày 30 — Ray cast từ camera**

- Dùng `MeshRayCast` (system param của Bevy) với tia bắt đầu từ vị trí camera, hướng `forward`. Đọc ví dụ `mesh_ray_cast` của đúng tag. Log tên/entity trúng.
- Học: `Ray3d`, `GlobalTransform`, cấu hình/filter ray cast. (Tên `RayCastSettings` đã đổi thành `MeshRayCastSettings` ở bản mới, ví dụ cho thấy API này đổi theo version, nên **đừng dùng crate `bevy_mod_raycast` cũ**.)
- Xong khi: bắn vào một hộp/enemy thì log được entity bị trúng.

**Ngày 31 — Gây damage + enemy chết**

- Lọc kết quả ray cast: chỉ lấy entity có `Enemy`, lấy hit gần nhất (không bắn xuyên tường nếu có vật cản che). Trừ `Health`, hết máu thì `despawn` + cộng điểm.
- Học: `Query::get_mut(entity)`, xử lý `Result`/`Option` khi lấy component.
- Xong khi: bắn chết được quái, điểm tăng.

**Ngày 32 — Phản hồi khi bắn**

- Muzzle flash (ánh sáng/khối sáng hiện 0.05s), hit marker, enemy nháy trắng khi trúng (đổi material tạm), **cooldown bắn** (fire rate) bằng Timer.
- Học: component `Lifetime(Timer)` và system tự despawn, đổi material của entity.
- Xong khi: bắn có cảm giác, không bắn liên thanh vô hạn tốc.

**Ngày 33 — Đạn & nạp đạn (tùy chọn)**

- Resource/component `Ammo`, phím R nạp. Hiển thị đạn trên HUD. Nếu thấy thừa, **bỏ qua** và dùng ngày này đệm.
- Học: state nhỏ trong component, cập nhật UI.
- Xong khi: có giới hạn đạn hoặc quyết định không làm.

**Ngày 34 — Cân bằng #1 + `config.rs`**

- Gom các hằng số (tốc độ, máu, damage, fire rate, thời gian spawn) vào `config.rs`. Chơi thử và chỉnh cho đủ khó.
- Học: `const`, module, `pub`, `use crate::config::*`.
- Xong khi: chỉnh độ khó chỉ bằng sửa 1 file.

**Ngày 35 — Đệm**

- Tag `week-5`. Bạn lúc này đã có **core gameplay**: di chuyển, bắn, quái, máu, điểm. Nếu hụt giờ, từ đây có thể cắt bớt phần sau (xem mục 4).

---

### TUẦN 6 — Game state, wave, HUD

**Ngày 36 — States**

- `enum GameState { Menu, Playing, Paused, GameOver }` (derive `States`). Dùng `OnEnter`/`OnExit`, `run_if(in_state(...))` để chỉ chạy system của gameplay trong `Playing`.
- Học: `States`, `NextState`, run condition. Rất giống state machine/guard trong NestJS.
- Xong khi: system gameplay không chạy ở Menu.

**Ngày 37 — Menu chính**

- UI Menu: tiêu đề + nút Play. Bấm thì chuyển sang `Playing`. Dùng ví dụ `ui/` (button) của đúng tag (API nút bấm/widget thay đổi theo version).
- Học: UI button/interaction, đổi state từ system.
- Xong khi: mở game → Menu → bấm Play → vào trận.

**Ngày 38 — Game Over + chơi lại**

- Máu Player về 0 → `GameOver`, hiện điểm cuối + nút Chơi lại. Reset trận: dọn mọi entity gameplay (dùng marker `DespawnOnExit` hoặc despawn tay), reset `Score`, `Health`.
- Học: dọn entity khi đổi state, reset resource.
- Xong khi: chết → chơi lại nhiều lần mà không có entity "ma" từ ván trước.

**Ngày 39 — Wave**

- Resource `Wave { number, enemies_left }`. Hết quái thì sang wave kế (nhiều quái hơn, nhanh hơn một chút). Hiện "Wave N".
- Học: `Resource` có logic, kết hợp Timer spawn với wave.
- Xong khi: chơi qua được ít nhất wave 3 với độ khó tăng dần.

**Ngày 40 — HUD hoàn chỉnh + high score**

- HUD: máu, điểm, wave, (đạn). Lưu high score trong bộ nhớ (resource); lưu file là tùy chọn (`serde` + `serde_json`).
- Học: bố cục UI (flex), `serde` nếu làm.
- Xong khi: HUD gọn, high score hiển thị ở Game Over.

**Ngày 41 — Pause**

- Esc trong `Playing` → `Paused` (nhả chuột, hiện "Paused"), Esc lần nữa tiếp tục.
- Học: chuyển state hai chiều, quản lý cursor theo state.
- Xong khi: pause/resume không làm hỏng chuột hoặc timer.

**Ngày 42 — Đệm**

- Tag `week-6`. Từ đây là **demo chơi được hoàn chỉnh** (dù toàn khối màu). Backup repo lên GitHub.

---

### TUẦN 7 — Asset 3D, âm thanh, hiệu ứng

**Ngày 43 — Load model glTF đầu tiên**

- Tải 1 pack CC0 (Quaternius hoặc Kenney), chép vài file `.glb` vào `assets/models/`. Làm bài load 1 model hiển thị giữa arena, chỉnh scale/hướng. Dựa theo ví dụ `load_gltf` của đúng tag.
- Học: `AssetServer::load`, scene root, đường dẫn tương đối `assets/`, chạy từ thư mục gốc project.
- Xong khi: model hiển thị đúng kích cỡ, hướng.

**Ngày 44 — Thay model cho enemy**

- Dùng model quái thay cube đỏ. Giữ logic (collider = khoảng cách/hộp tưởng tượng) như cũ, model chỉ là vỏ ngoài. Xoay model nhìn về Player.
- Học: model glTF là cây entity con; marker nằm ở root; cẩn thận khi raycast trúng mesh con (cần truy ngược lên entity cha).
- Xong khi: quái bằng model chạy đuổi và bắn chết như bản cube.

**Ngày 45 — Animation (time-box 3 tiếng)**

- Thử chạy animation "walk" của model quái (animation player/graph, xem ví dụ `animation/` đúng tag). **Nếu không xong trong hôm nay, giữ model tĩnh** và tiếp tục.
- Học: `AnimationPlayer`, `AnimationGraph` (nếu làm).
- Xong khi: quái có animation đi, hoặc bạn quyết định bỏ qua.

**Ngày 46 — Môi trường & texture**

- Thay hộp vật cản/tường bằng prop trong Kenney kit (hoặc texture gạch/bê tông từ Poly Haven/ambientCG). Thêm ánh sáng môi trường, màu nền, fog nhẹ.
- Học: texture + `StandardMaterial` (base color texture, normal map), `AmbientLight`, `ClearColor`.
- Xong khi: arena nhìn ra khung cảnh, không còn toàn khối xám.

**Ngày 47 — Âm thanh**

- Chọn ~6 file `.ogg`: bắn, trúng quái, quái chết, nhặt coin, bị thương, click UI. Thêm nhạc nền loop. Phát bằng entity audio (`AudioPlayer` + `PlaybackSettings`), kích hoạt từ các event đã có.
- Học: audio trong Bevy, `PlaybackSettings` (loop/despawn), trigger âm thanh từ event.
- Xong khi: mọi hành động chính đều có tiếng, nhạc nền loop không vỡ.

**Ngày 48 — UI polish + hiệu ứng mất máu**

- Font Kenney, màu sắc nhất quán. Khi bị thương: nháy đỏ viền màn hình ngắn. Thêm hiệu ứng nhỏ khi quái chết (khối nhỏ bay ra, scale về 0, hoặc cho nháy).
- Học: UI overlay full-screen, animate bằng Timer.
- Xong khi: game có "cảm giác" phản hồi rõ khi bị đánh/giết quái.

**Ngày 49 — Đệm**

- Tag `week-7`. Cập nhật `CREDITS.md`.

---

### TUẦN 8 — Cân bằng, đóng gói, hoàn thiện

**Ngày 50 — Playtest**

- Chơi 10 ván, ghi lại bug và chỗ khó chịu vào file `TODO.md`. Nhờ 1–2 người chơi thử nếu được, nhìn họ chơi, đừng giải thích.
- Xong khi: có danh sách bug/UX xếp theo mức độ.

**Ngày 51 — Fix bug**

- Sửa bug nghiêm trọng (crash, kẹt state, entity ma). Kiểm tra spawn có bị tích tụ không.
- Xong khi: không còn crash, chơi 20 phút liền ổn.

**Ngày 52 — Cài đặt**

- Độ nhạy chuột và âm lượng chỉnh được (resource + vài nút/phím). Phím tắt rõ ràng hiển thị ở Menu (hướng dẫn điều khiển).
- Xong khi: người lạ nhìn Menu biết cách chơi.

**Ngày 53 — Build release**

- `cargo build --release` (không bật `dynamic_linking`). Copy thư mục `assets/` cạnh file thực thi. Chạy thử bản release **ngoài** thư mục project.
- Học: profile release, đường dẫn assets khi chạy file exe riêng.
- Xong khi: file chạy được độc lập.

**Ngày 54 — Đóng gói & phát hành**

- Nén zip (exe + `assets/` + `README` hướng dẫn chơi + `CREDITS.md`). Tùy chọn: đăng lên itch.io hoặc GitHub Releases. Quay clip ngắn làm demo.
- Xong khi: người khác tải về, giải nén, chạy được.

**Ngày 55 — Stretch / đệm**

- Nếu còn hứng: loại quái thứ 2 (nhanh hơn), power-up (hồi máu), vũ khí thứ 2. Hoặc chỉ nghỉ.

**Ngày 56 — Tổng kết**

- Viết retrospective: học được gì, gì khó nhất, gì làm lại. Chọn dự án tiếp theo (thêm physics với một engine như Avian/Rapier, multiplayer, animation nâng cao, v.v.).

---

## 4. Nếu bị trễ: cắt theo thứ tự này

1. Bỏ **animation** (ngày 45), giữ model tĩnh.
2. Bỏ **đạn/nạp đạn** (ngày 33) và **tách enemy** (ngày 27).
3. Bỏ **texture & môi trường** (ngày 46), giữ khối màu.
4. Bỏ **high score lưu file**, **settings** (ngày 52).
5. Bỏ **asset 3D hoàn toàn**: chỉ giữ âm thanh. Demo vẫn hợp lệ.

**Không cắt**: di chuyển FPS, bắn, quái, máu, state Menu/Playing/GameOver. Đó là lõi của demo.

---

## 5. Checklist "demo hoàn thành"

- [ ] Mở game ra Menu, bấm Play vào trận
- [ ] Di chuyển WASD, nhìn bằng chuột, nhảy
- [ ] Bắn bằng chuột, quái trúng đạn thì chết
- [ ] Quái spawn theo wave, đuổi theo và gây damage
- [ ] HUD: máu, điểm, wave
- [ ] Chết thì Game Over, chơi lại được nhiều lần
- [ ] Pause bằng Esc
- [ ] Có âm thanh bắn/trúng/nhạc nền
- [ ] Có bản build release chạy độc lập
- [ ] `CREDITS.md` ghi nguồn asset

---

## 6. Những cái bẫy hay gặp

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

## 7. Nhật ký tiến độ (copy mỗi ngày)

```
Ngày N
- Làm được:
- Kẹt ở đâu:
- Rust/Bevy mới hiểu:
- Việc dời sang hôm sau:
```
