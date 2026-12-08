---
status: To Do
milestone: 1
---
# 23 - Dựng vài hàng cỏ tĩnh và bóng đổ

## Mục đích

Có mặt sàn với các hàng phân biệt được để quan sát bước nhảy sau này.

## Phạm vi

Mở rộng `WorldPlugin` để dựng vài hàng cỏ tĩnh và nguồn sáng. Đổi khối tham chiếu thành mốc tại ô xuất phát trên sàn. Đặt kích thước hàng và màu cỏ trong `world/config.rs`. Nếu player cần kích thước ô ở thẻ sau, lấy từ một giá trị do `world` cung cấp qua `world/mod.rs`.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Nhìn thấy các mép hàng, mốc xuất phát đứng trên mặt sàn và bóng của mốc đổ lên cỏ.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/22 - Dựng camera tĩnh cho bản viết lại|thẻ 22]] trước.
