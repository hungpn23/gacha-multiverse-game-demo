---
status: To Do
milestone: 5
phase: rewrite
---
# 35 - Gắn và gỡ RidingLog khi đứng trên gỗ

## Mục đích

Khôi phục đứng trên gỗ, trôi theo gỗ và rơi nước khi hụt chỗ đáp.

## Phạm vi

Đọc hàng đã đáp sau cập nhật cú nhảy và vị trí mới của gỗ. Khi Player đứng đủ sâu trên mặt gỗ, lưu liên kết, đặt Y tại mặt trên, dịch X theo gỗ nếu ô tới không bị cây đá chặn, và cập nhật cột logic theo X làm tròn. Gỡ liên kết khi nhảy, rời gỗ hoặc reset. Khi dừng trên sông mà không còn gỗ đỡ, giữ dáng rơi nước của bản cũ và gửi `RunRequest::End`. Kiểm tra chặn bởi cây đá đầy đủ sau thẻ 41.

## Kiểm tra trong game

Chạy `cargo run`. Thử đáp giữa gỗ, nhảy khỏi gỗ và đáp hụt. Player chỉ được chở khi đứng trên gỗ. Đáp xuống nước làm Player hạ thấp, dẹt và kết thúc lượt. Chơi lại xóa liên kết gỗ cũ.

## Đối chiếu

[`legacy-src/scene/river.rs`](../../legacy-src/scene/river.rs), [`legacy-src/player.rs`](../../legacy-src/player.rs).

## Thứ tự

Sau [[Board/26 - Cho Player nhảy trong map|thẻ 26]], [[Board/31 - Reset nhân vật và camera khi chơi lại|thẻ 31]], [[Board/34 - Dùng chung chuyển động quay vòng cho xe và gỗ|thẻ 34]].
