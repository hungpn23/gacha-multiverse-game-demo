---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/game-development
---
# Va chạm với vật cản

**Mức độ:** Chưa đánh giá.

Va chạm là việc xác định hai đối tượng gặp hoặc chồng lên nhau, rồi quyết định điều gì xảy ra. Trong game này, nhân vật cần dừng lại khi đi tới khối hộp nhưng vẫn có thể đi dọc theo mặt khối. Hình ảnh của khối không tự chặn chuyển động: code phải xét vị trí và giới hạn của nó.

Phần đang dùng trong game xét hai trục X, Z trên mặt sàn. Mỗi khối có phạm vi vuông cố định, được nới thêm 0.2 đơn vị để camera không lọt vào mặt khối. Di chuyển được xử lý lần lượt theo X rồi Z để nhân vật có thể trượt dọc theo khối. Cách này coi vật cản chặn theo toàn bộ chiều cao; chưa hỗ trợ đứng trên khối hoặc nhảy qua khối. Khối xanh đang xoay dùng hình vuông bao ngoài, nên ở một số góc nhân vật sẽ dừng cách hình nhìn thấy một khoảng nhỏ.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo, chạy `mkdir -p tmp`. Mỗi ví dụ là một chương trình Rust thuần độc lập, không mở cửa sổ: sao chép riêng từng ví dụ vào `tmp/collision.rs`, rồi chạy `rustc --edition 2024 tmp/collision.rs -o tmp/collision && ./tmp/collision`. Ví dụ giản lược phép tính của game, không sử dụng Bevy.

## Ví dụ 1 — Tìm mép vật cản

Khối cam có tâm X = 1.5, rộng 1.0; camera cần cách khối 0.2 đơn vị.

```rust
fn main() {
    let center_x = 1.5;
    let half_width = 0.5;
    let player_margin = 0.2;
    let left_limit = center_x - half_width - player_margin;
    let right_limit = center_x + half_width + player_margin;
    println!("Giới hạn X: {left_limit:.1} đến {right_limit:.1}");
}
```

Kết quả dự kiến: `Giới hạn X: 0.8 đến 2.2`. Phạm vi lớn hơn hình hộp vì có khoảng cách dành cho camera.

**Thử lỗi compiler:** đổi `half_width` thành `"0.5"`; phép trừ số với chuỗi không hợp lệ. Nếu đổi `player_margin` thành `0.0`, chương trình vẫn biên dịch nhưng camera không còn khoảng hở: đây là kết quả có thể không như mong muốn, không phải lỗi compiler.

## Ví dụ 2 — Dừng trước mặt khối

Nhân vật đi theo X từ 0.5 đến 1.0, trong khi mép cho phép là 0.8. Phép kiểm tra đoạn đi tránh bỏ sót mặt khối ngay cả khi vị trí dự kiến nằm sâu hơn bên trong.

```rust
fn main() {
    let current_x = 0.5;
    let desired_x = 1.0;
    let left_limit = 0.8;
    let mut next_x = desired_x;

    if current_x <= left_limit && desired_x > left_limit {
        next_x = left_limit;
    }

    println!("X sau khi di chuyển: {next_x:.1}");
}
```

Kết quả dự kiến: `X sau khi di chuyển: 0.8`. Ví dụ chỉ xét một mặt và giả sử nhân vật đang ở trước mặt đó.

**Thử lỗi compiler:** đổi `let mut next_x` thành `let next_x`; Rust không cho gán lại biến không khai báo mutable. Nếu bỏ khối `if`, chương trình vẫn chạy nhưng nhân vật có thể đi vào vật cản.

## Ví dụ 3 — Trượt dọc mặt khối

Nhân vật muốn đi chéo: hướng X bị chặn, còn hướng Z vẫn được áp dụng. Ví dụ này giả sử đã xác định được rằng đang ở sát mặt khối.

```rust
fn main() {
    let current_x = 0.8;
    let current_z = 0.0;
    let movement_x = 0.1;
    let movement_z = 0.1;
    let left_limit = 0.8;
    let mut next_x = current_x + movement_x;

    if current_x <= left_limit && next_x > left_limit {
        next_x = left_limit;
    }

    let next_z = current_z + movement_z;
    println!("Vị trí X/Z: {next_x:.1}, {next_z:.1}");
}
```

Kết quả dự kiến: `Vị trí X/Z: 0.8, 0.1`. X không đổi nhưng Z vẫn tăng; trong game còn cần kiểm tra Z với tất cả vật cản khác.

**Thử lỗi compiler:** thay `movement_z = 0.1` bằng `movement_z = "0.1"`; không thể cộng số với chuỗi. Nếu dừng cả Z chỉ vì X bị chặn, chương trình vẫn biên dịch nhưng nhân vật sẽ không trượt dọc tường như mong muốn.

## Liên quan

- [[3D coordinates|Tọa độ 3D]]: cần biết X và Z biểu diễn vị trí nào để xác định giới hạn trên mặt sàn.
- [[Transform]]: game lưu vị trí hiện tại của camera và khối trong dữ liệu này; phép kiểm tra quyết định vị trí mới có thể đi đến.
- [[Query]]: game đọc thông tin các vật cản khi cập nhật chuyển động của nhân vật.

## Tự kiểm tra

1. Khối có tâm X = 4, nửa chiều rộng 0.75 và khoảng hở 0.2: nhân vật đi từ bên trái sẽ dừng tại X bao nhiêu?
2. Tại sao xử lý riêng X và Z giúp đi dọc theo mặt khối?
3. Điều gì xảy ra nếu đổi chiều rộng hình ảnh của khối nhưng quên cập nhật phạm vi va chạm?

Các ví dụ được kiểm tra bằng lệnh ở trên; hành vi trong cửa sổ game cần được chơi thử riêng.
