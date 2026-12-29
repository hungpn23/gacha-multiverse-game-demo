# Yêu cầu viết lại game Crossy Road

Chuyển toàn bộ game từ [legacy-src](../legacy-src) sang [src](../src) để code dễ đọc, dễ mở rộng, dễ bảo trì và sửa đổi. Giữ lối chơi, điều khiển, cách hiển thị và dữ liệu lưu tương thích với mã bản cũ đang có. Dùng [board](Board/Board.base) để theo dõi từng phần chuyển và cách nghiệm thu.

`cargo run` từ root chạy bản `src`. Bản này đang được chuyển từng phần và dùng lưới cố định để thử Player. Các thẻ 22–46 mô tả toàn bộ phạm vi đích. Các thẻ 01–21 ghi lại lịch sử của bản cũ. Khi mô tả lịch sử và hành vi khác nhau, đối chiếu trực tiếp với `legacy-src`.

## 0. Nguyên tắc chung

- Dùng Bevy theo phiên bản ghim trong [Cargo.toml](../Cargo.toml). Khi cần tra API, đối chiếu tài liệu và ví dụ cùng phiên bản.
- Đối chiếu từng phần với bản cũ trước khi sửa. Giữ thông số và hành vi người chơi quan sát được, kể cả khi đổi cách lưu dữ liệu hoặc lịch system.
- Cùng seed và cấu hình phải sinh cùng bản đồ. Giữ điều khiển, điều kiện kết thúc lượt, dữ liệu kỷ lục và vòng đời reset.

## 1. Camera (quan trọng nhất)

- Giữ camera trực giao với bề rộng 16 m, pitch 48°, yaw 20°, khoảng cách 40 m, đích trước người chơi 3.5 m và tốc độ nội suy 5/s. Giữ bề rộng nhìn thấy khi kích thước cửa sổ đổi. Dùng Y hướng lên và −Z hướng tiến.
- `CameraRig` theo dõi hàng xa nhất đã đáp và mốc cuộn, bám X hiển thị trong giới hạn world. Đọc vị trí sau khi Player nhảy hoặc được gỗ chở. Giữ cơ chế tự cuộn với tốc độ và gia tốc mặc định đều bằng 0 như bản cũ.
- Sau khi Bevy cập nhật phép chiếu và transform toàn cục, kiểm tra thua ở mép dưới.

## 2. Ánh sáng và render

- Khôi phục hướng sáng, bóng, ambient, màu nền, vật liệu mờ, MSAA và ngoại hình vật thể từ bản cũ. Gom dữ liệu mesh và material tại module dựng hình có trách nhiệm tương ứng.
- Mặt đất ở Y = 0. Lưới thử dùng ô 1 m để kiểm tra chuyển động. Map hoàn chỉnh dùng nền và vật thể theo hàng như `legacy-src/scene`.

## 3. Thế giới dạng lưới và sinh hàng (strip) ngẫu nhiên

- `WorldPlugin` sở hữu hàng cỏ, đường, ray, sông và dữ liệu ô bị chặn. Nhịp sinh đi trước Player 20 hàng, dọn quá 10 hàng sau mốc cuộn của camera. Vật thể trong hàng có cùng vòng đời với hàng.
- Giữ seed, quy luật chọn hàng, thứ tự lấy số ngẫu nhiên, đoạn đầu an toàn và giới hạn các chuỗi hàng nguy hiểm. Đối chiếu cả các RNG riêng theo hàng cho xe, tàu, sông, biên và coin.
- Nền chính phủ X từ −12 đến 12, dải biên thêm hai cột mỗi bên. Hai dải cây đá chặn các cột ngoài khoảng −5 đến 5. Cỏ rải cây đá và giữ cột giữa thông, độ khó tăng theo quãng đường như bản cũ.
- Khi chơi lại, dọn hàng và dữ liệu ô chặn, reset seed/bộ sinh để quay lại cùng map.

## 4. Người chơi

- Giữ ngoại hình gà khối và điểm gốc ở cột 0, hàng 0. Dùng vị trí ô logic đã đáp cho luật đi theo ô, điểm, coin và thế giới. Dùng `Transform` cho vị trí và scale đang hiển thị. Trong lúc đang dùng khối thử, tâm của khối ở Y = 0.5 để đáy nằm trên mặt đất.
- WASD hoặc mũi tên nhảy một ô theo hướng tương ứng mỗi lần nhấn. Mỗi cú nhảy kéo dài 0.1 giây, nội suy XZ bằng smoothstep và đi theo quỹ đạo parabol cao 0.35 m trên trục Y. Cú nhảy chỉ cập nhật vị trí hiển thị. Từ chối nhảy vào ô bị chặn.
- `Player.jump: Option<Jump>` theo dõi cú nhảy hiện tại. `Player.pending_jump_dir` giữ một hướng chờ, lấy ở frame sau khi đáp. Đối chiếu xử lý nhiều phím cùng frame và phím mới đến khi dùng hướng chờ theo thẻ 26.
- Chơi lại khôi phục vị trí ô, transform, cú nhảy, hướng chờ và liên kết gỗ.

## 5. Chướng ngại và va chạm

- **Đường.** Xe con và xe tải chạy ngang, quay vòng theo giới hạn, với số lượng và tốc độ theo độ khó. Trong `Playing`, xe va chạm khi cùng hàng theo Z hiển thị đã làm tròn và các khoảng X chạm nhau. Player bị dẹt khi thua.
- **Ray.** Tàu giữ tốc độ từ 40 đến dưới 44 m/s, pha chờ ban đầu theo seed, chu kỳ chờ 3 giây và đèn nháy 1 giây trước khi chạy. Tàu chỉ hiện và dùng được kiểm tra va chạm trong pha chạy.
- **Sông.** Gỗ chạy ngang và quay vòng. Khi Player đã đáp đủ sâu trên gỗ, cập nhật vị trí, cột logic và cao độ theo mặt gỗ. Cây đá ở biên giữ Player trong vùng chơi, gỗ tiếp tục trôi. Player rơi xuống nước và kết thúc lượt khi vị trí đứng không còn gỗ đỡ. Nhảy khỏi gỗ, xuống nước hoặc chơi lại phải xử lý liên kết theo đúng vòng đời.

## 6. Trạng thái game và UI

- Giữ vòng lặp Menu → Playing → GameOver → Playing. Menu có nút START GAME và Enter. Màn GAME OVER có PLAY AGAIN, R và Enter. Gameplay của lượt chạy trong `Playing`. Xe con và xe tải tiếp tục di chuyển trong cả `Menu` và `GameOver`.
- Điểm là hàng xa nhất đã đáp. Coin xuất hiện ở ô cỏ hợp lệ, có coin cố định ở hàng −1, chỉ nhặt khi đã đáp. HUD điểm và coin hiện trong lúc chơi. Màn thua hiện Score và Best.
- Kỷ lục và tổng coin đọc từ `progress.json`. Khi kết thúc lượt, cập nhật kỷ lục nếu vượt điểm cũ và cộng coin của lượt vào tổng. Lưu cả hai qua `progress.tmp` rồi đổi tên sang `progress.json`. Khi chưa có file, cả hai giá trị bắt đầu từ 0.
- `DebugPlugin` hỗ trợ kiểm tra bằng P để in vị trí và K để chốt lượt thử ở mốc tương ứng. Kiểm tra vòng chơi hoàn chỉnh với debug tắt.

## 7. Cấu trúc dự án đề xuất

- `main.rs` lắp plugin. Mỗi plugin đăng ký system và sở hữu dữ liệu của tính năng mình. Đặt const ở `config.rs` và chỉ mở những phần module khác cần đọc hoặc gọi.
- `GamePlugin` chốt `RunRequest` và điều phối vòng đời. Player, world, camera, điểm và UI khởi tạo hoặc dọn phần mình sở hữu ở mốc chuyển trạng thái phù hợp.
- Dùng thứ tự system có thể đọc và kiểm tra được khi có quan hệ ghi rồi đọc. Ví dụ, bước chở trên gỗ chạy sau cập nhật chuyển động, camera đọc sau bước chở, và hệ thống kết thúc lượt đọc yêu cầu sau các bước kiểm tra thua.
- So tên và đơn vị, dòng trống, trách nhiệm hàm và module với [quy ước dự án](../AGENTS.md) và AGENTS.md chung.

## 8. Cách làm việc

- [Board](Board/Board.base) có danh sách Viết lại và lịch sử bản cũ. Thẻ 22–28 phụ trách cảnh, Player và camera. Thẻ 29–39 chuyển vòng chơi và chướng ngại. Thẻ 40–42 nối bản đồ sinh liên tục và các điều kiện theo map. Thẻ 43–45 chuyển điểm, coin và kỷ lục. Thẻ 46 nghiệm thu cả vòng chơi.
- Ông tự viết code theo từng bước nhỏ. Agent hướng dẫn mục tiêu, logic và cách kiểm tra trong game, rồi review khi được yêu cầu. Xem quy trình bắt đầu task trong [AGENTS.md](../AGENTS.md).
- Chỉ hoàn thành thẻ khi kết quả thấy trong game khớp với bản cũ ở phần thẻ phụ trách. Khi kiểm tra dữ liệu kỷ lục, dùng file trong thư mục kiểm tra riêng.
