---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/config.rs"
  - "src/player.rs"
  - ".context/Board/05 - Nhảy theo ô và nhận lệnh liên tiếp.md"
verified_at: 2026-12-01
---

# 05 - Nhảy theo ô và nhận lệnh liên tiếp

Thẻ gốc: [[Board/05 - Nhảy theo ô và nhận lệnh liên tiếp|05 - Nhảy theo ô và nhận lệnh liên tiếp]].

Mục tiêu: đi từ phím bấm đến một bước nhảy có nội suy, độ cao và nén khi đáp. Mỗi lần nhấn tương ứng tối đa một lệnh, không phải liên tục giữ phím để tự đi.

## Đọc code theo từng đoạn

### Thông số nhảy

Nguồn: `src/config.rs`, dòng 14–18.

```rust
  14 | pub const PLAYER_HOP_DURATION: f32 = 0.12;
  15 | pub const PLAYER_HOP_HEIGHT: f32 = 0.35;
  16 | pub const PLAYER_SQUASH_START_PROGRESS: f32 = 0.75;
  17 | pub const PLAYER_LANDING_SQUASH: f32 = 0.18;
  18 | pub const PLAYER_COLLISION_HALF_WIDTH: f32 = 0.35;
```

Thời gian mỗi bước 0,12 giây; độ cao tối đa 0,35; giai đoạn nén bắt đầu tại 75% tiến độ; mức nén cực đại 0,18. Nửa chiều rộng va chạm 0,35 được dùng bởi cơ chế khác ở task 13 và 16. Các hằng số này là giá trị logic, không có đơn vị pixel.

### Nhận một hướng theo thứ tự ưu tiên

Nguồn: `src/player.rs`, dòng 161–179.

```rust
 161 | fn input_direction(keys: &ButtonInput<KeyCode>) -> Option<IVec2> {
 162 |     if keys.just_pressed(KeyCode::KeyW) || keys.just_pressed(KeyCode::ArrowUp) {
 163 |         return Some(IVec2::new(0, -1));
 164 |     }
 165 |
 166 |     if keys.just_pressed(KeyCode::KeyS) || keys.just_pressed(KeyCode::ArrowDown) {
 167 |         return Some(IVec2::new(0, 1));
 168 |     }
 169 |
 170 |     if keys.just_pressed(KeyCode::KeyA) || keys.just_pressed(KeyCode::ArrowLeft) {
 171 |         return Some(IVec2::new(-1, 0));
 172 |     }
 173 |
 174 |     if keys.just_pressed(KeyCode::KeyD) || keys.just_pressed(KeyCode::ArrowRight) {
 175 |         return Some(IVec2::new(1, 0));
 176 |     }
 177 |
 178 |     None
 179 | }
```

`&ButtonInput<KeyCode>` chỉ mượn trạng thái phím; `-> Option<IVec2>` cho biết có thể không có lệnh. Bốn `if` lần lượt xét W/mũi tên lên `(0,-1)`, S/xuống `(0,1)`, A/trái `(-1,0)`, D/phải `(1,0)`. `||` là HOẶC ngắn mạch. `return Some(...)` kết thúc ngay, vì thế nếu nhiều phím cùng mới nhấn thì thứ tự W, S, A, D quyết định hướng; không tạo đường chéo. Không phím nào khớp thì trả `None` ở dòng cuối.

### move_player: lệnh đệm, nội suy và đáp

Nguồn: `src/player.rs`, dòng 81–148.

```rust
  81 | pub(crate) fn move_player(
  82 |     keys: Res<ButtonInput<KeyCode>>,
  83 |     time: Res<Time>,
  84 |     blocked: Res<BlockedCells>,
  85 |     camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
  86 |     player: Single<(&mut Player, &mut Transform)>,
  87 | ) {
  88 |     let (camera, camera_transform) = *camera;
  89 |     let (mut player, mut transform) = player.into_inner();
  90 |
  91 |     if player.hop.is_none()
  92 |         && let Some(direction) = player.buffered_direction.take()
  93 |     {
  94 |         player.start_hop(
  95 |             direction,
  96 |             transform.translation,
  97 |             &blocked,
  98 |             camera,
  99 |             camera_transform,
 100 |         );
 101 |     }
 102 |
 103 |     if let Some(direction) = input_direction(&keys) {
 104 |         if player.hop.is_some() {
 105 |             if player.buffered_direction.is_none() {
 106 |                 player.buffered_direction = Some(direction);
 107 |             }
 108 |         } else {
 109 |             player.start_hop(
 110 |                 direction,
 111 |                 transform.translation,
 112 |                 &blocked,
 113 |                 camera,
 114 |                 camera_transform,
 115 |             );
 116 |         }
 117 |     }
 118 |
 119 |     let Some(mut hop) = player.hop.take() else {
 120 |         return;
 121 |     };
 122 |
 123 |     hop.time_since_hop_start_seconds += time.delta_secs();
 124 |
 125 |     let progress = (hop.time_since_hop_start_seconds / config::PLAYER_HOP_DURATION).min(1.0);
 126 |     let smooth_progress = progress * progress * (3.0 - 2.0 * progress);
 127 |
 128 |     transform.translation = hop.from.lerp(hop.to, smooth_progress);
 129 |     transform.translation.y += 4.0 * config::PLAYER_HOP_HEIGHT * progress * (1.0 - progress);
 130 |
 131 |     let landing_progress = (progress - config::PLAYER_SQUASH_START_PROGRESS).max(0.0);
 132 |     let landing_progress = landing_progress / (1.0 - config::PLAYER_SQUASH_START_PROGRESS);
 133 |     let flatten_amount = landing_progress * config::PLAYER_LANDING_SQUASH;
 134 |
 135 |     transform.scale = Vec3::new(
 136 |         1.0 + flatten_amount,
 137 |         1.0 - flatten_amount,
 138 |         1.0 + flatten_amount,
 139 |     );
 140 |
 141 |     if progress >= 1.0 {
 142 |         player.grid_position = hop.destination;
 143 |         transform.translation = hop.to;
 144 |         transform.scale = Vec3::ONE;
 145 |     } else {
 146 |         player.hop = Some(hop);
 147 |     }
 148 | }
```

- Dòng 81–89: nhận phím, thời gian giữa các lần cập nhật, ô chặn, camera và nhân vật. `Single<(&mut Player, &mut Transform)>` lấy đúng một entity có cả hai thành phần; `into_inner()` cho phép sửa. Camera là đầu vào kiểm tra ranh giới trong `start_hop` (task 06).
- Dòng 91–101: nếu chưa nhảy và có lệnh đệm, `take()` lấy `Some(direction)` và thay ô đệm bằng `None`, rồi thử nhảy. `if ... && let ...` yêu cầu cả hai điều kiện.
- Dòng 103–117: khi có lần nhấn mới, nếu đang nhảy thì chỉ cất khi ô đệm còn trống; đã có lệnh đệm thì bỏ qua lệnh tiếp theo. Nếu chưa nhảy, gọi `start_hop` ngay. Không có hàng đợi vô hạn.
- Dòng 119–121: `let Some(mut hop) = ... else { ... };` lấy bước nhảy ra và đặt `player.hop` thành `None`; nếu không có bước thì kết thúc system. Dòng 123–125 cộng `delta_secs`, chia cho 0,12 và chặn tối đa 1. Ví dụ sau 0,06 giây, tiến độ `p=0,5`.
- Dòng 126–128: `smooth_progress = p²(3−2p)` là smoothstep, từ 0 đến 1, vận tốc đầu/cuối mượt; `lerp(a,b,t) = a + (b−a)t` trên từng tọa độ. Với `p=.5`, hệ số vẫn `.5`, nhân vật ở giữa hai điểm.
- Dòng 129: cộng độ cao `4 × 0,35 × p × (1−p)`. Tại p=0 hoặc 1, độ cao bằng 0; p=.5 đạt 0,35. Đây là đường cong dựng hình, không mô phỏng trọng lực thật.
- Dòng 131–139: `max(0)` chỉ bắt đầu nén từ p=.75; chia cho `.25` đưa phần cuối về 0–1. `flatten_amount=landing_progress×.18`; scale X/Z thành `1+flatten_amount`, Y thành `1−flatten_amount`. Đến cuối, ngay sau đó nhánh đáp đặt lại scale 1, nên hiệu ứng nén không giữ nguyên.
- Dòng 141–147: khi p≥1, cập nhật ô logic, gắn chính xác vị trí đích và reset scale; nếu chưa xong, trả `Hop` vào `Some(hop)` để frame sau tiếp tục. Dữ liệu ô không chuyển sang đích ngay lúc vừa nhấn.

## Tính thử một bước từ ô (0,0) lên (0,-1)

Giả sử bắt đầu từ `from=(0,0,0)`, `to=(0,0,-1)`, bỏ qua sai số thời gian:

- Sau `.03` giây, `p=.25`, hệ số smoothstep `.25² × (3−2×.25)=.15625`; Z hiển thị khoảng `-.15625`, Y tăng `4×.35×.25×.75=.2625`. Ô logic vẫn `(0,0)`.
- Sau `.06` giây, `p=.5`, Z `-.5`, độ cao `.35`; ô logic vẫn `(0,0)`.
- Sau `.105` giây, `p=.875`; `landing_progress=(.875−.75)/.25=.5`, `flatten_amount=.09`, scale khoảng `(1.09,.91,1.09)`.
- Đến `.12` giây, p đạt 1, vị trí đặt đúng `(0,0,-1)`, scale được trả về 1 và ô logic đổi thành `(0,-1)`.

Trong game các cập nhật không nhất thiết rơi đúng những thời điểm này; chúng chỉ minh họa công thức. Nếu giữ một phím mà không tạo lần `just_pressed` mới, hàm nhận hướng không tự sinh vô hạn bước.

## Đọc thêm kiến thức liên quan

Tham khảo thêm: [[Knowledge/Rust/if let|if let]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Option|Option]], [[Knowledge/Rust/let else|let else]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/04 - Tạo nhân vật và vị trí trên lưới|Task 04]] · [[Codebase/Review theo task/06 - Chặn ô có cây đá và giới hạn phía sau|Task 06]] →
