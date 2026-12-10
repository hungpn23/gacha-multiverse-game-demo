---
status: To Do
milestone: 1
---
# 23 - Dựng bản đồ lưới ô vuông

## Mục đích

Có một bản đồ cố định nhìn rõ từng ô để làm mốc quan sát các bước nhảy.

## Phạm vi

- Dùng `WorldPlugin` dựng vài hàng và cột gồm các ô vuông `1 m × 1 m` trên mặt phẳng XZ. Tâm các ô liền kề cách nhau `1 m`, tâm ô xuất phát có `X = 0`, `Z = 0`, và mặt trên các ô ở `Y = 0`.
- Xen kẽ hai màu cỏ theo từng ô và thêm nguồn sáng có bóng đổ. Đặt kích thước ô và màu cỏ trong `world/config.rs`. Khi phần di chuyển cần kích thước ô, dùng giá trị do `world` cung cấp qua `world/mod.rs`.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Nhìn rõ đường phân chia từng ô, thấy đáy khối nhân vật chạm mặt ô xuất phát và bóng của khối đổ lên sàn.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/22 - Dựng nhân vật khối lập phương và camera tĩnh|thẻ 22]] trước.
