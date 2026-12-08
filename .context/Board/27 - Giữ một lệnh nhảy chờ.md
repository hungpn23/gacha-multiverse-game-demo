---
status: To Do
milestone: 2
---
# 27 - Giữ một lệnh nhảy chờ

## Mục đích

Thực hiện được một cú nhảy kế tiếp khi người chơi bấm phím trong cú hiện tại.

## Phạm vi

Giữ `pending_hop_direction` cạnh `active_hop` trong dữ liệu nội bộ của `PlayerPlugin`. Lưu hướng đầu tiên nhận được trong lúc đang nhảy. Khi đáp, lấy lệnh đó để bắt đầu cú kế tiếp.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Từ ô xuất phát, bấm `W` rồi bấm `D` khi nhân vật còn trên không. Quan sát hai cú nhảy liên tiếp và bấm `F2` sau khi đáp để xác nhận cột 1, hàng −1. Có thể tăng tạm thời lượng nhảy trong `player/config.rs` để dễ bấm trong lúc đang nhảy.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/26 - Nhảy một ô bằng WASD|thẻ 26]] trước.
