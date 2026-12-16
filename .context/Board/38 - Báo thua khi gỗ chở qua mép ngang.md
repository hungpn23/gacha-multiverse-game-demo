---
status: To Do
milestone: 5
phase: rewrite
---
# 38 - Báo thua khi gỗ chở qua mép ngang

## Mục đích

Khôi phục thua khi gỗ chở Player qua mép ngang màn hình.

## Phạm vi

Ở `PostUpdate` sau cập nhật transform toàn cục và phép chiếu, kiểm tra Player đang được gỗ chở và nằm ngoài mép ngang. Bỏ qua khi camera chưa có đích render hoặc điểm nằm ngoài phạm vi độ sâu. Áp dụng dáng rơi như bản cũ, rồi gửi yêu cầu kết thúc cho `GamePlugin`. Cho bước chốt yêu cầu nhận được cả va chạm trong `Update` và việc vượt mép trong `PostUpdate`.

## Kiểm tra trong game

Chạy `cargo run`. Đứng trên gỗ rồi để trôi qua mép ngang, dùng cửa sổ hẹp nếu cần. Kiểm tra hiệu ứng và `GameOver`, sau đó kiểm tra lại đường thua bằng xe.

## Đối chiếu

[`legacy-src/game/mod.rs`](../../legacy-src/game/mod.rs), [`legacy-src/camera.rs`](../../legacy-src/camera.rs).

## Thứ tự

Sau [[Board/33 - Báo kết thúc lượt khi đụng xe|thẻ 33]], [[Board/36 - Cho camera đọc vị trí sau khi gỗ chở người|thẻ 36]].
