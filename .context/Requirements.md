# Yêu cầu: Game kiểu Crossy Road bằng Rust + Bevy

> Đây là yêu cầu và thiết kế dự kiến; xem [[Overview|tổng quan]] để biết trạng thái hiện tại.

## Hình ảnh tham khảo

![Hình ảnh tham khảo game kiểu Crossy Road](Templates/sample.png)

## 0. Nguyên tắc chung
- Dùng Rust và Bevy (bản stable mới nhất). Ghim version trong Cargo.toml.
  API của Bevy đổi nhiều giữa các bản, nên hãy đọc docs/examples đúng version
  đó thay vì viết theo trí nhớ. Nếu không chắc API nào, hãy kiểm tra trước.
- Dùng ECS đúng cách: logic nằm trong system, dữ liệu nằm trong component/resource.
  Chia thành các Plugin riêng cho từng mảng (camera, world, player, vehicles, ui...).
- Chưa có art. Mọi vật thể dùng khối hộp đổ màu (Cuboid) làm placeholder.
  Phải thiết kế sao cho sau này thay bằng model glTF chỉ cần sửa ở một chỗ
  (resource chứa handle mesh/material, hoặc hàm spawn riêng cho từng loại vật thể).

## 1. Camera (quan trọng nhất)
- Dùng Camera3d với Projection::Orthographic. Không dùng perspective.
- ScalingMode::FixedHorizontal, chiều rộng mặc định hiện tại 16 đơn vị thế giới,
  để độ rộng thế giới nhìn thấy không đổi khi cửa sổ đổi tỉ lệ.
- Các thông số nằm trong một Resource tên CameraRig, mặc định:
    pitch    = 48° (ước lượng từ ảnh tham khảo; độ cao nhìn xuống so với mặt phẳng ngang)
    yaw      = 20° (ước lượng từ ảnh tham khảo; làm các làn đường dốc nhẹ về bên phải màn hình)
    distance = 40.0 (với ortho chỉ cần đủ xa để không bị clip)
    zoom_width = 16.0 đơn vị thế giới
    follow_lerp_speed = 5.0
- Quy ước toạ độ: Y hướng lên, người chơi tiến về phía -Z, ô lưới 1.0 đơn vị.
- Vị trí camera mỗi frame:
    offset = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch) * Vec3::Z * distance
    camera.translation = lerp(camera.translation, target + offset, follow_lerp_speed * dt)
    giữ hướng camera cố định theo pitch và yaw trong lúc di chuyển, như video tham khảo.
  Nếu thấy làn đường dốc sai bên (dốc trái thay vì phải), đổi dấu yaw.
- Điểm target của camera không đặt đúng chỗ nhân vật. Dịch về phía trước khoảng 3,5 ô
  để nhân vật nằm ở khoảng 1/3 dưới màn hình, nhìn thấy nhiều hàng phía trước hơn phía sau.
- Camera chỉ đi theo trục Z (tiến lên) và X nhẹ nhàng. Không bao giờ lùi lại
  khi người chơi đi lùi. Chỉ cập nhật target theo hàng xa nhất đã đạt tới.
- Auto-scroll: camera tự trôi về phía trước với tốc độ chậm tăng dần.
  Nếu nhân vật bị đẩy ra khỏi mép dưới màn hình thì thua (có thể thêm "đại bàng"
  bay xuống bắt người chơi nếu đứng yên quá lâu, bản đầu có thể bỏ qua).
- Debug: phím 1/2 chỉnh pitch, 3/4 chỉnh yaw, 5/6 chỉnh zoom_width,
  phím 0 in giá trị hiện tại ra log để tôi copy lại. Không bắt buộc dùng egui.

## 2. Ánh sáng và render
- 1 DirectionalLight từ trên cao lệch về một bên, bật shadows.
  Cấu hình shadow cho ortho cho vừa phạm vi nhìn thấy, tránh bóng bị vỡ hoặc cắt.
- AmbientLight sáng vừa phải để mặt khuất không bị đen hẳn.
- Phong cách flat shading, bề mặt mờ hoàn toàn: StandardMaterial với
  perceptual_roughness = 1.0, metallic = 0.0, reflectance thấp. Không dùng texture.
- Màu nền clear color nhạt, bảng màu pastel giống ảnh tham khảo.
  Mỗi loại làn có màu riêng: cỏ (xanh nhạt, xen kẽ 2 tông để nhìn rõ từng hàng),
  đường (xám xanh đậm kèm vạch trắng nhạt), ray (nâu xám), sông (xanh dương).
- MSAA bật (hoặc anti-aliasing tương đương) để cạnh khối không bị răng cưa.

## 3. Thế giới dạng lưới và sinh hàng (strip) ngẫu nhiên
- Mỗi hàng là một entity cha có component Lane { row_index, kind }.
  Các vật thể trong hàng là con của entity đó, để despawn gọn.
- LaneKind: Grass, Road, Rail, River.
- Nền chính mỗi hàng hiện rộng từ X = -12 đến 12; khu vực chơi từ X = -5 đến 5.
  Cây hoặc đá phủ các ô từ -14 đến -6 và từ 6 đến 14 trên mọi loại hàng,
  gồm cả hai cột cỏ bổ sung mỗi bên, để tạo biên chặn có thể nhìn thấy.
- Resource WorldGenerator giữ seed (dùng một RNG có seed, để tái hiện được) và chỉ số
  hàng cao nhất đã sinh. Mỗi frame: nếu hàng xa nhất chưa sinh cách người chơi
  dưới 20 hàng thì sinh thêm. Hàng nằm sau camera quá 10 hàng thì despawn.
- Quy tắc sinh:
    + Mấy hàng đầu luôn là cỏ an toàn.
    + Không sinh quá 3 làn đường liền nhau, không quá 2 làn sông liền nhau,
      và sau chuỗi nguy hiểm dài thì chèn 1 hàng cỏ.
    + Cỏ: rải cây/đá ngẫu nhiên làm ô bị chặn (lưu trong HashSet<(i32, i32)>
      hoặc component trên từng hàng). Luôn chừa ít nhất 1 lối đi thông suốt.
    + Độ khó (tốc độ xe, mật độ) tăng dần theo số hàng đã qua.
- Mỗi làn đường/ray/sông có hướng và tốc độ riêng, chọn ngẫu nhiên khi sinh.

## 4. Người chơi
- Component Player, vị trí logic là toạ độ ô (i32, i32), tách riêng khỏi Transform.
- Input: phím mũi tên hoặc WASD, và vuốt/chạm nếu dễ thêm. Hỗ trợ buffer 1 lệnh,
  nên bấm liên tiếp nhanh vẫn mượt.
- Mỗi lần nhảy là một animation ngắn (khoảng 0.12s): nội suy vị trí theo easing,
  thêm độ cao dạng parabol theo Y, nén/giãn nhẹ khi đáp xuống.
  Trong lúc nhảy không nhận lệnh mới (trừ buffer).
- Không cho nhảy vào ô bị chặn (cây, đá). Cho phép đi lùi nhưng không vượt quá
  giới hạn camera phía sau.
- Điểm số = số hàng xa nhất đã tiến tới. Có thêm coin nhặt được rải trên cỏ.
- Mô hình nhân vật tạm: vài khối hộp ghép lại (thân trắng, mỏ cam, mắt đen).

## 5. Chướng ngại và va chạm
- Đường: xe là khối hộp có kích thước khác nhau (xe nhỏ, xe tải dài hơn),
  chạy thẳng theo hướng làn, ra khỏi vùng nhìn thấy thì quay vòng hoặc despawn rồi
  sinh lại ở đầu bên kia. Giữ khoảng cách tối thiểu giữa các xe cùng làn.
- Ray: tàu chạy với tốc độ từ 40 đến dưới 44 đơn vị/giây. Sau khi tàu chạy qua,
  bắt đầu chờ 3 giây; tiếp đó đèn cảnh báo nhấp nháy 1 giây trước lượt tàu
  tiếp theo. Chu kỳ không phụ thuộc khoảng cách tới người chơi.
- Sông: không có đất. Người chơi phải nhảy lên các khúc gỗ đang trôi.
  Đứng trên gỗ thì di chuyển cùng gỗ (cộng vận tốc của gỗ vào vị trí).
  Rơi xuống nước hoặc bị gỗ đưa ra ngoài mép màn hình thì thua.
- Va chạm: không dùng physics engine. Dùng kiểm tra AABB 1 chiều theo trục X
  trong cùng hàng (so khoảng [x - w/2, x + w/2] của xe với người chơi). Đơn giản và chính xác.
- Khi thua: xe cán thì nhân vật bị dẹt, rơi nước thì có hiệu ứng nhỏ,
  rồi chuyển sang trạng thái GameOver.

## 6. Trạng thái game và UI
- States của Bevy: Menu → Playing → GameOver (có thể thêm Paused).
- UI bằng bevy_ui: điểm hiện tại ở góc trái trên, coin ở góc phải trên,
  màn GameOver có điểm số, điểm cao nhất (lưu file đơn giản) và nút chơi lại.
- Chơi lại phải dọn sạch entity cũ (dùng DespawnOnExit/StateScoped hoặc tương đương
  theo đúng version Bevy đang dùng) và reset resource.

## 7. Cấu trúc dự án đề xuất
  src/
    main.rs            // App::new, thêm plugin, states
    camera.rs          // CameraRig, follow, auto-scroll, debug keys
    world.rs           // Lane, LaneKind, WorldGenerator, spawn/despawn hàng
    player.rs          // input, hop animation, điểm số
    obstacles.rs       // xe, tàu, gỗ, va chạm
    visuals.rs         // resource chứa mesh/material placeholder, bảng màu
    ui.rs              // HUD, menu, game over
    config.rs          // hằng số cân bằng game (tốc độ, mật độ, kích thước ô...)

## 8. Cách làm việc
- Làm theo từng mốc và đảm bảo cargo run chạy được sau mỗi mốc:
    1. Cửa sổ, camera ortho đúng góc, vài hàng tĩnh, ánh sáng + bóng. Gửi ảnh chụp
       màn hình để tôi chỉnh pitch/yaw trước khi làm tiếp.
    2. Người chơi nhảy theo ô, camera follow + auto-scroll.
    3. Sinh hàng vô hạn và despawn phía sau.
    4. Xe, va chạm, game over, điểm số.
    5. Ray và sông + gỗ.
    6. UI, menu, lưu điểm cao, coin, tinh chỉnh độ khó.
- Mọi con số cân bằng đặt trong config.rs, không hard-code rải rác.
- Code có chú thích ngắn ở những chỗ dễ nhầm (hệ toạ độ, dấu của yaw, thứ tự system).
- Nếu có lựa chọn thiết kế nào chưa rõ, chọn phương án đơn giản nhất
  và ghi chú lại trong comment thay vì hỏi lại.
