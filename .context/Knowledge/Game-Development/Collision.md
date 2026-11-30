---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/game-development
---
# Va chạm với vật cản

**Mức độ:** Chưa đánh giá.

Va chạm là việc xác định hai đối tượng gặp hoặc chồng lên nhau, rồi quyết định điều gì xảy ra. Ví dụ, nhân vật cần dừng lại khi đi tới khối hộp nhưng vẫn có thể đi dọc theo mặt khối. Hình ảnh của khối không tự chặn chuyển động: code phải xét vị trí và giới hạn của nó.

Một cách xử lý là xét hai trục X, Z trên mặt sàn. Mỗi khối có phạm vi vuông cố định, được nới thêm 0.2 đơn vị để camera không lọt vào mặt khối. Di chuyển được xử lý lần lượt theo X rồi Z để nhân vật có thể trượt dọc theo khối. Cách này coi vật cản chặn theo toàn bộ chiều cao; chưa hỗ trợ đứng trên khối hoặc nhảy qua khối. Nếu khối xoay dùng hình vuông bao ngoài, ở một số góc nhân vật sẽ dừng cách hình nhìn thấy một khoảng nhỏ.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo, chạy `mkdir -p tmp`. Ví dụ là một chương trình Rust thuần độc lập, không mở cửa sổ: sao chép riêng ví dụ vào `tmp/collision.rs`, rồi chạy `rustc --edition 2024 tmp/collision.rs -o tmp/collision && ./tmp/collision`. Ví dụ giản lược phép tính va chạm, không sử dụng Bevy.

## Ví dụ — Tìm mép vật cản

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

## Liên quan

- [[3D coordinates|Tọa độ 3D]]: cần biết X và Z biểu diễn vị trí nào để xác định giới hạn trên mặt sàn.
- [[Transform]]: có thể lưu vị trí của camera và khối trong dữ liệu này; phép kiểm tra quyết định vị trí mới có thể đi đến.
- [[Query]]: game đọc thông tin các vật cản khi cập nhật chuyển động của nhân vật.
