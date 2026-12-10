---
status: To Do
milestone: 2
---
# 27 - Giữ một lệnh nhảy chờ

## Mục đích

Thực hiện được một cú nhảy kế tiếp khi người chơi bấm phím trong cú hiện tại.

## Phạm vi

Khi nhân vật có `ActiveHop`, gắn component `PendingHopDirection` lên cùng entity để giữ hướng đầu tiên vừa nhận. Giữ nguyên hướng đó đến khi đáp. Sau khi đã chốt `Transform.translation` và gỡ `ActiveHop`, dùng hướng chờ ở lượt cập nhật kế tiếp để bắt đầu cú nhảy từ điểm vừa đáp, rồi gỡ `PendingHopDirection`.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Từ ô xuất phát, bấm `W` rồi bấm `D` khi nhân vật còn trên không. Quan sát hai cú nhảy liên tiếp và bấm `P` sau khi đáp để thấy tâm khối `(1, 0.5, −1)` với ô cạnh `1 m`. Có thể tăng tạm thời lượng nhảy trong `player/config.rs` để dễ bấm trong lúc đang nhảy.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/26 - Nhảy một ô bằng WASD|thẻ 26]] trước.
