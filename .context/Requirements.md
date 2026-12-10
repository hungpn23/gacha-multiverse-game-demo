# Yêu cầu: Game kiểu Crossy Road bằng Rust + Bevy

Người chơi nhảy qua đường, đường ray và sông để tiến xa nhất có thể. Bản viết lại trước mắt dùng các hàng cố định để kiểm tra di chuyển, chướng ngại và luồng bắt đầu, kết thúc, chơi lại. Các tính năng mở rộng được ghi ở từng mục.

`src/` là mã của bản viết lại và hiện mới có bộ khung. `legacy-src/` là mã tham khảo cho hành vi của bản cũ. Xem [[Board/Board.base|board]] để theo dõi công việc và [README](../README.md#cây-thư-mục-đích) để xem cây thư mục chi tiết.

## 0. Nguyên tắc chung

- Dùng phiên bản Bevy được ghim trong [`Cargo.toml`](../Cargo.toml), hiện là `0.20.1`. Tra tài liệu và ví dụ đúng phiên bản khi cần xác minh API.
- Chia code theo tính năng. Plugin của tính năng sở hữu việc đăng ký system và khởi tạo dữ liệu của mình. System xử lý hành vi, component và resource giữ dữ liệu.
- Dùng khối hộp đổ màu làm hình mẫu. Gom việc chọn mesh và material của từng loại vật thể tại nơi dựng hình của tính năng để sau này thay model glTF tại một chỗ.

## 1. Camera (quan trọng nhất)

- Dùng `Camera3d` với `Projection::Orthographic` và `ScalingMode::FixedHorizontal`. Giữ bề rộng nhìn thấy là 16 đơn vị thế giới khi đổi tỉ lệ cửa sổ.
- Các giá trị mặc định nằm trong `camera/config.rs`. Dùng `pitch = 48°`, `yaw = 20°`, `distance = 40.0`, `zoom_width = 16.0` và `follow_lerp_speed = 5.0`. `CameraPlugin` khởi tạo `CameraRig` trong `camera/mod.rs`. Resource này giữ thông số đang dùng và mốc hàng xa nhất khi camera bám theo nhân vật.
- Y hướng lên, người chơi tiến về `-Z` và mỗi ô lưới rộng `1.0` đơn vị. Giữ góc camera cố định theo pitch và yaw. Dấu của yaw quyết định hướng nghiêng của các hàng trên màn hình.
- Dịch đích bám về phía trước khoảng `3.5` ô để nhân vật nằm gần một phần ba dưới màn hình. Tính độ lệch camera bằng `Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch) * Vec3::Z * distance`, rồi nội suy vị trí camera về đích bám cộng độ lệch theo `follow_lerp_speed * dt`. Camera tiến theo hàng xa nhất đã đáp và giữ mốc đó khi người chơi lùi. Khi nhân vật được gỗ chở, camera đọc X đã được cập nhật để tính đích bám ngang.
- Ở đợt sau, bổ sung camera tự cuộn về phía trước với tốc độ tăng dần. Kiểm tra mép dưới cho mọi nhân vật và kết thúc lượt khi người chơi tụt qua mép này. Nếu cần chỉnh góc trong lúc chạy, dùng `DebugPlugin` cho các phím `1/2` chỉnh pitch, `3/4` chỉnh yaw, `5/6` chỉnh độ rộng và `0` in giá trị.

## 2. Ánh sáng và render

- 1 DirectionalLight từ trên cao lệch về một bên, bật shadows.
  Cấu hình shadow cho ortho cho vừa phạm vi nhìn thấy, tránh bóng bị vỡ hoặc cắt.
- AmbientLight sáng vừa phải để mặt khuất không bị đen hẳn.
- Phong cách flat shading, bề mặt mờ hoàn toàn: StandardMaterial với
  perceptual_roughness = 1.0, metallic = 0.0, reflectance thấp. Không dùng texture.
- Màu nền clear color nhạt, bảng màu pastel.
  Mỗi loại làn có màu riêng: cỏ (xanh nhạt, xen kẽ 2 tông để nhìn rõ từng ô),
  đường (xám xanh đậm kèm vạch trắng nhạt), ray (nâu xám), sông (xanh dương).
- MSAA bật (hoặc anti-aliasing tương đương) để cạnh khối không bị răng cưa.

## 3. Thế giới dạng lưới và sinh hàng (strip) ngẫu nhiên

- Đợt hiện tại bắt đầu bằng một lưới cố định trên mặt phẳng XZ, với mỗi ô có kích thước `1 m × 1 m` và mặt trên ở `Y = 0`. Quy ước `1` đơn vị thế giới là `1 m`. `WorldPlugin` dựng hàng, đèn, xe, tàu và gỗ. Kích thước ô và thông số dựng cảnh thuộc `world/config.rs`. Player dùng cùng kích thước ô do world cung cấp.

Khi bổ sung sinh hàng liên tục, áp dụng các yêu cầu sau.

- Mỗi hàng là một entity cha có component Lane { row_index, kind }.
  Các vật thể trong hàng là con của entity đó, để despawn gọn.
- LaneKind: Grass, Road, Rail, River.
- Đặt nền chính mỗi hàng từ X = -12 đến 12, với khu vực chơi từ X = -5 đến 5.
  Cây hoặc đá phủ các ô từ -14 đến -6 và từ 6 đến 14 trên mọi loại hàng,
  gồm cả hai cột cỏ bổ sung mỗi bên, để tạo biên chặn có thể nhìn thấy.
  Khi camera cần giới hạn ngang, lấy cùng giá trị mà `world` dùng để sinh hàng.
- Resource WorldGenerator giữ seed (dùng một RNG có seed, để tái hiện được) và chỉ số
  hàng cao nhất đã sinh. Mỗi frame: nếu hàng xa nhất chưa sinh cách người chơi
  dưới 20 hàng thì sinh thêm. Sau khi camera cập nhật mốc, dùng mốc mới để despawn
  các hàng nằm sau camera quá 10 hàng.
- Quy tắc sinh:
    + Mấy hàng đầu luôn là cỏ an toàn.
    + Không sinh quá 3 làn đường liền nhau, không quá 2 làn sông liền nhau,
      và sau chuỗi nguy hiểm dài thì chèn 1 hàng cỏ.
    + Cỏ: rải cây/đá ngẫu nhiên làm ô bị chặn (lưu trong HashSet<(i32, i32)>
      hoặc component trên từng hàng). Luôn chừa ít nhất 1 lối đi thông suốt.
    + Độ khó (tốc độ xe, mật độ) tăng dần theo số hàng đã qua.
- Mỗi làn đường/ray/sông có hướng và tốc độ riêng, chọn ngẫu nhiên khi sinh.

## 4. Người chơi

- `PlayerPlugin` tạo một khối lập phương cạnh `1 m` làm nhân vật mẫu. `Player` là component dùng để nhận diện nhân vật. `Transform.translation` lưu tọa độ tâm khối. Lúc xuất phát, tâm ở `(0.0, 0.5, 0.0)` để đáy nằm trên mặt ô tại cột `0`, hàng `0`.
- Mỗi lần bấm WASD theo một hướng thì nhân vật nhảy một ô. Tính điểm đáp từ vị trí hiện tại và kích thước ô do `world/mod.rs` cung cấp. Gắn `ActiveHop` lên nhân vật để giữ dữ liệu của cú nhảy hiện tại. Nội suy cú nhảy khoảng `0.12` giây theo easing và dùng đường parabol theo Y. Giữ thời lượng và độ cao trong `player/config.rs`. Khi đáp, đặt tọa độ đúng điểm đã tính và gỡ `ActiveHop`.
- Trong lúc nhảy, component `PendingHopDirection` giữ tối đa một hướng chờ. Dùng và gỡ component này ở lượt cập nhật sau khi đáp.
- Khi mở rộng điều khiển và địa hình, đổi X và Z của điểm đáp thành chỉ số ô theo kích thước ô, rồi tra dữ liệu cây và đá của world trước khi bắt đầu cú nhảy. Bổ sung phím mũi tên, giới hạn đi lùi theo camera và hiệu ứng nén nhẹ khi đáp. Có thể bổ sung vuốt hoặc chạm sau khi cơ chế bàn phím hoạt động ổn định.
- Điểm số dự kiến là số hàng xa nhất đã tiến tới. Dùng Z tại điểm đáp và kích thước ô để tính chỉ số hàng. Coin được rải trên cỏ. Khi bổ sung ngoại hình cho nhân vật, có thể ghép vài khối hộp để tạo thân trắng, mỏ cam và mắt đen.

## 5. Chướng ngại và va chạm

- **Đường.** Dựng một xe chạy ngang trên hàng cố định rồi quay vòng ở mép làn. Khi có nhiều xe, dùng khối hộp với kích thước khác nhau và giữ khoảng cách tối thiểu giữa các xe cùng làn.
- **Sông.** Xe và gỗ dùng `WrapMovement` để mô tả tốc độ theo X và mép quay vòng. `WorldPlugin` đăng ký một system dùng chung trong `world/movement.rs`. Khi gỗ đỡ nhân vật, phần sông gắn `RidingLog` để lưu ID khúc gỗ và cập nhật X của nhân vật. Gỡ liên kết khi nhảy được chấp nhận, mất chỗ đứng hoặc bắt đầu lượt mới.
- **Ray.** Tàu chạy từ 40 đến dưới 44 đơn vị/giây. Sau mỗi lượt tàu chạy qua, chờ 3 giây rồi nháy đèn 1 giây trước chuyến tiếp theo. Chu kỳ hoạt động độc lập với khoảng cách tới người chơi. Trong pha chạy, tàu cung cấp dữ liệu `Vehicle` để dùng chung bước va chạm với xe.
- **Điều kiện thua.** Xe và tàu chỉ va chạm khi cùng hàng với nhân vật và các khoảng theo X giao nhau. Khi gỗ đang chở nhân vật và nhân vật vượt mép ngang màn hình, camera báo kết thúc lượt. Cả hai nguồn gửi `RunRequest::End` cho `GamePlugin`.
- Khi mở rộng thử thách qua sông, thêm điều kiện kết thúc lượt khi đáp xuống nước. Bổ sung hiệu ứng nhân vật bị dẹt khi xe cán và hiệu ứng rơi nước ở các thẻ tương ứng.

## 6. Trạng thái game và UI

- `GamePlugin` khởi tạo `GameState` ở `Menu`. `RunRequest::Start` được chấp nhận ở `Menu` hoặc `GameOver` để vào `Playing`. `RunRequest::End` được chấp nhận ở `Playing` để sang `GameOver`. `GamePlugin` là nơi duy nhất ghi `NextState<GameState>`. Hệ thống di chuyển chỉ cập nhật trong `Playing`.
- Trong đợt này, `PlayerPlugin` và `CameraPlugin` tự reset vị trí, mốc theo dõi và dữ liệu còn sót của lượt trước ở `OnEnter(Playing)`. Cảnh cố định được dùng lại. Khi có đối tượng có vòng đời theo lượt, plugin sở hữu chúng tự dọn và khởi tạo lại lúc chuyển trạng thái. `WorldPlugin` chuẩn bị dữ liệu world theo lượt ở `OnEnter(Playing)`.
- `DebugPlugin` dùng `P` để in tọa độ tâm nhân vật từ `Transform.translation`, dùng `Enter` và `K` để gửi yêu cầu bắt đầu hoặc kết thúc trong lúc phát triển. `UiPlugin` dựng nút **Bắt đầu** và **Chơi lại**, gửi cùng `RunRequest::Start` và dọn nút khi rời màn. Sau khi nối nút, kiểm tra vòng chơi với `DebugPlugin` tạm tắt.
- Giao diện đầy đủ dự kiến hiển thị điểm hiện tại ở góc trên trái và coin ở góc trên phải. Màn `GameOver` hiển thị điểm lượt chơi và kỷ lục lưu cục bộ.

## 7. Cấu trúc dự án đề xuất

- `main.rs` lắp các plugin của `camera/`, `player/`, `world/`, `game/`, `ui/` và `debug/` khi cần. Mỗi plugin đăng ký system của tính năng mình. Dùng `pub(super) fn` cho system mà plugin cha đăng ký và `fn` cho hàm phụ dùng riêng trong module.
- Thêm `config.rs` khi tính năng có thông số cần gom lại, trong chính module sở hữu các thông số đó. Đặt resource cạnh nơi khởi tạo và quản lý nó, chẳng hạn `CameraRig` cạnh `CameraPlugin`. `PlayerBundle` thuộc player. Chỉ mở kiểu hoặc quyền đọc mà feature khác cần dùng.
- Khi cần biết dữ liệu hiện tại, đọc qua component hoặc resource do bên sở hữu cung cấp. Khi cần báo một việc hoặc gửi yêu cầu, dùng `Message`. Khi cần bảo đảm thứ tự trong một schedule, mỗi plugin dùng `.in_set(...)` để gắn system của mình vào `SystemSet`. `GamePlugin` khai báo thứ tự và điều kiện chạy của các nhóm trong `game/schedule.rs`.
- Khi đã có cơ chế chở trên gỗ, xếp `Movement` → `Carry` → `Camera`. Kiểm tra va chạm sau cập nhật vị trí. Khi camera kiểm tra mép trong `PostUpdate`, xếp system nhận `RunRequest` sau bước kiểm tra để xử lý yêu cầu từ cả va chạm và camera.
- Nếu sau này cần lắp `TrafficPlugin` và `RiverPlugin` độc lập, tách bước quay vòng dùng chung vào `WrapMovementPlugin` rồi đăng ký plugin này một lần trong `main.rs`.

## 8. Cách làm việc

- Dùng [[Board/Board.base|board]] để theo dõi thứ tự và phạm vi của từng thẻ. Các thẻ 22–39 là kế hoạch của đợt viết lại hiện tại. Các thẻ 01–21 ghi lại công việc trên bản cũ.
- Thứ tự triển khai hiện tại là cảnh tĩnh và camera (22–23), nhân vật và camera bám theo (24–28), luồng lượt chơi qua debug (29–31), xe và va chạm (32–33), gỗ, tàu và kiểm tra mép ngang (34–38), rồi nút Bắt đầu và Chơi lại (39).
- Mỗi lần làm một thẻ nhỏ. Chạy `cargo run` từ thư mục gốc và đối chiếu kết quả ghi trên thẻ. Kết quả có thể quan sát trong cửa sổ game hoặc từ log ở terminal qua `DebugPlugin`. Báo kết quả để review trước khi sang thẻ tiếp theo.
- Giữ chú thích ngắn ở những chỗ dễ nhầm như hệ tọa độ, dấu của yaw và quan hệ thứ tự giữa các system.
